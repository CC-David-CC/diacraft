//! Deterministic scene-to-paper mapping. Source units have no asserted physical scale.
use crate::{
    ImportError, Limits,
    scene::{Element, bad_number},
};
#[derive(Debug, Clone, Copy)]
pub(crate) struct Point {
    pub x: f64,
    pub y: f64,
}
#[derive(Debug, Clone, Copy)]
pub(crate) struct Bounds {
    pub min: Point,
    pub max: Point,
}
#[derive(Debug, Clone, Copy)]
pub(crate) struct PageTransform {
    bounds: Bounds,
    width: f64,
    height: f64,
}
impl Bounds {
    pub fn of(e: &Element, budget: &mut crate::work::Budget<'_>) -> Result<Self, ImportError> {
        if matches!(e.kind.as_str(), "line" | "arrow" | "freedraw")
            && let Some(first) = e.points.first()
        {
            let count = u64::try_from(e.points.len()).map_err(|_| ImportError::limit())?;
            budget.charge(count, 0)?;
            budget.report.work.bounds_points = budget.report.work.bounds_points.checked_add(count).ok_or_else(ImportError::limit)?;
            let p = source_point(e, *first);
            let mut bounds = Self { min: p, max: p };
            for point in e.points.iter().skip(1) {
                let p = source_point(e, *point);
                bounds.include(Self { min: p, max: p });
            }
            if e.kind == "freedraw" && bounds.min.x == bounds.max.x && bounds.min.y == bounds.max.y {
                let radius = crate::paint::line_px(e).max(1.) * 0.5;
                bounds.min.x -= radius;
                bounds.min.y -= radius;
                bounds.max.x += radius;
                bounds.max.y += radius;
            }
            return Ok(bounds);
        }
        let (s, c) = e.angle.sin_cos();
        let w = c.abs() * e.width + s.abs() * e.height;
        let h = s.abs() * e.width + c.abs() * e.height;
        let x = e.x + e.width * 0.5;
        let y = e.y + e.height * 0.5;
        Ok(Self { min: Point { x: x - w * 0.5, y: y - h * 0.5 }, max: Point { x: x + w * 0.5, y: y + h * 0.5 } })
    }
    pub fn include(&mut self, other: Self) {
        self.min.x = self.min.x.min(other.min.x);
        self.min.y = self.min.y.min(other.min.y);
        self.max.x = self.max.x.max(other.max.x);
        self.max.y = self.max.y.max(other.max.y);
    }
}
impl PageTransform {
    pub fn for_bounds(bounds: Bounds, limits: &Limits) -> Result<Self, ImportError> {
        let width = (bounds.max.x - bounds.min.x).max(1.0) + 48.0;
        let height = (bounds.max.y - bounds.min.y).max(1.0) + 48.0;
        let max = limits.max_page_extent.min(1_000_000.0);
        if !width.is_finite() || !height.is_finite() || width > max || height > max {
            return Err(bad_number());
        }
        Ok(Self { bounds, width, height })
    }
    pub fn map(&self, p: Point) -> Result<Point, ImportError> {
        let q = Point { x: page_axis(p.x - self.bounds.min.x), y: page_axis(self.bounds.max.y - p.y) };
        if !q.x.is_finite() || !q.y.is_finite() {
            return Err(bad_number());
        }
        Ok(q)
    }
    pub fn page_inches(&self) -> (f64, f64) {
        (self.width / 96.0, self.height / 96.0)
    }
}

/// A saved relative point rotated about the element's original centre, in source coordinates.
pub(crate) fn source_point(e: &Element, p: [f64; 2]) -> Point {
    let (s, c) = e.angle.sin_cos();
    let [x, y] = p;
    let [cx, cy] = e.point_centre;
    let dx = x - cx;
    let dy = y - cy;
    Point { x: e.x + cx + dx * c - dy * s, y: e.y + cy + dx * s + dy * c }
}

/// Chosen source-unit mapping; one finite displacement, with the fixed margin.
pub(crate) fn page_axis(delta: f64) -> f64 {
    (delta + 24.) / 96.
}

#[cfg(kani)]
mod kani_proofs;
