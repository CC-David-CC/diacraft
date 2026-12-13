//! **DiaCraft's one relief**: the effect that stands for the reference application's 3-D and styled files, applied by code to our own shapes.
//!
//! A figure is its **front**, a closed outline, and the same outline moved by a **depth**: the faces between them that a viewer sees. Each face is a closed polygon in the coordinates the figure
//! is written in ([`Co`]: shares of the box and fixed lengths), so that a resize moves a face as it moves the front, and a drop scale follows a fixed depth. **The faces are real editable
//! geometry**, one closed path a run of edges, classed by the side they look to ([`Face`]): the caller paints each class with its own shade and draws the faces first, then the front over them.
//!
//! **The depth is a function of the front's places** ([`faces_with`]): an oblique depth moves each place by the same amount ([`faces`]), and a perspective depth moves each a share of the way to
//! a vanishing point, which is the family's own to choose. Which edges are seen is decided at the figure's nominal size: an edge is seen when its outward normal points the way the depth goes.

use crate::stencil::Co;
use crate::stencil::maths::SameMaths;

/// The side a face looks to: the side of its edges' outward normals that is the larger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::stencil) enum Face {
    /// Faces that look up or down: painted a step lighter.
    Top,
    /// Faces that look left or right: painted a step darker.
    Side,
}

/// One face: a run of seen edges of one class, as a closed polygon (the first place is the last).
#[derive(Clone, Debug)]
pub(in crate::stencil) struct Strip {
    pub face: Face,
    pub outline: Vec<(Co, Co)>,
}

/// The most places a front may have: past it the figure gets no faces (a figure drawn by a table has far fewer).
pub(in crate::stencil) const MAX_FRONT: usize = 512;

/// The faces of `front` (a closed outline, the last place not repeating the first) pushed back by `offset`, at a figure of `nominal` size.
pub(in crate::stencil) fn faces(front: &[(Co, Co)], offset: (Co, Co), nominal: (f64, f64)) -> Vec<Strip> {
    faces_with(front, |(x, y)| (x.plus(offset.0), y.plus(offset.1)), nominal)
}

/// [`faces`] with the back place of each front place given by `back`.
pub(in crate::stencil) fn faces_with(front: &[(Co, Co)], back: impl Fn((Co, Co)) -> (Co, Co), (width, height): (f64, f64)) -> Vec<Strip> {
    let n = front.len();
    if !(3..=MAX_FRONT).contains(&n) {
        return Vec::new();
    }
    let at: Vec<(f64, f64)> = front.iter().map(|(x, y)| (x.value(width, height), y.value(width, height))).collect();
    let behind: Vec<(Co, Co)> = front.iter().map(|p| back(*p)).collect();
    let deep: Vec<(f64, f64)> = behind.iter().map(|(x, y)| (x.value(width, height), y.value(width, height))).collect();
    let next = |i: usize| (i + 1) % n;
    // The signed area says which way round the outline goes: positive is anticlockwise.
    let twice_area: f64 = (0..n)
        .map(|i| match (at.get(i), at.get(next(i))) {
            (Some(a), Some(b)) => a.0 * b.1 - b.0 * a.1,
            _ => 0.0,
        })
        .sum();
    let turn = if twice_area >= 0.0 { 1.0 } else { -1.0 };
    // For each edge, the class of the face it makes when it is seen.
    let seen: Vec<Option<Face>> = (0..n)
        .map(|i| {
            let (a, b, c, d) = (at.get(i)?, at.get(next(i))?, deep.get(i)?, deep.get(next(i))?);
            let normal = (turn * (b.1 - a.1), -turn * (b.0 - a.0));
            let push = ((c.0 - a.0 + d.0 - b.0) / 2.0, (c.1 - a.1 + d.1 - b.1) / 2.0);
            let facing = normal.0 * push.0 + normal.1 * push.1;
            let long = normal.0.same_hypot(normal.1) * push.0.same_hypot(push.1);
            (long > 0.0 && facing / long > 1e-6).then_some(if normal.1.abs() >= normal.0.abs() { Face::Top } else { Face::Side })
        })
        .collect();
    // The runs of edges of one class, cut where the class changes: start after an edge that differs from the one before it.
    let class = |i: usize| seen.get(i % n).copied().flatten();
    let start = (0..n).find(|i| class(*i) != class(i + n - 1)).unwrap_or(0);
    let mut strips = Vec::new();
    let mut k = 0;
    while k < n {
        let here = class(start + k);
        let mut length = 1;
        while k + length < n && class(start + k + length) == here {
            length += 1;
        }
        if let Some(face) = here {
            // The places of the run on the front, then the places behind them from the far end back.
            let places: Vec<usize> = (0..=length).map(|step| (start + k + step) % n).collect();
            let mut outline: Vec<(Co, Co)> = places.iter().filter_map(|i| front.get(*i).copied()).collect();
            outline.extend(places.iter().rev().filter_map(|i| behind.get(*i).copied()));
            if let Some(first) = outline.first().copied() {
                outline.push(first);
            }
            strips.push(Strip { face, outline });
        }
        k += length;
    }
    strips
}
