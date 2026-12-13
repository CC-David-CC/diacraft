//! The pinned `craft-effects` crate, the solids the 3-D effects are to be drawn with. Nothing of DiaCraft's draws with it yet: this holds the pin to what
//! the renderer will ask of it, a `kurbo` path in and shaded faces in paint order out.

use craft_effects::{Extrude, FillRule, PlanarFace, View, extrude};
use kurbo::{Rect, Shape};

/// A square, extruded, turned and seen without perspective: the front face, painted last, and the two walls the turn brings into view. The front face's area is the square's, shrunk
/// by how far it is turned from the viewer. Catches a pin whose crate does not project (the area stays that of the square) or paints the walls over the front.
#[test]
fn a_square_is_extruded_and_projected() {
    let square = Rect::new(0.0, 0.0, 100.0, 100.0);
    let view = View { rotation_x: 20.0, rotation_y: 30.0, rotation_z: 0.0, perspective: 0.0, ..View::default() };
    let facets = extrude(&square.to_path(0.1), FillRule::NonZero, square, Extrude { depth: 40.0, ..Extrude::default() }, view).unwrap();

    assert_eq!(facets.len(), 3);
    assert_eq!(facets.iter().filter(|f| f.side).count(), 2);
    let front = facets.last().unwrap();
    assert_eq!(front.end, Some(PlanarFace::Front));
    let facing = 20.0_f64.to_radians().cos() * 30.0_f64.to_radians().cos();
    assert!((front.path().area().abs() - 10_000.0 * facing).abs() < 1e-6, "{}", front.path().area());
    assert!(facets.iter().all(|f| f.brightness.is_finite() && f.path().is_finite()));
}
