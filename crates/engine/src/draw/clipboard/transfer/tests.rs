//! The numbers a transfer works out between two drawing scales, and what it does with a picture's relationship.

use std::sync::Arc;

use diacraft_doc::{ForeignData, Media, RawAttrs, Shape};

use super::*;

#[test]
fn the_ratio_of_two_drawing_scales_is_a_number_above_zero_or_none() {
    assert_eq!(ratio(1.0, 10.0), Some(10.0));
    assert_eq!(ratio(4.0, 2.0), Some(0.5));
    assert_eq!(ratio(3.0, 3.0), Some(1.0), "two pages of one scale move nothing");
    for (from, to) in [(1.0e-300, 1.0e300), (1.0, 0.0), (0.0, 1.0), (f64::NAN, 1.0), (1.0, -2.0), (1.0, f64::INFINITY)] {
        assert_eq!(ratio(from, to), None, "{from} to {to}");
    }
}

#[test]
fn a_coordinate_keeps_its_place_on_paper_and_one_past_the_limit_is_refused() {
    assert_eq!(shift_on_paper(3.0, 10.0), Some(27.0));
    assert_eq!(shift_on_paper(-4.0, 0.5), Some(2.0));
    assert_eq!(shift_on_paper(5.0, 1.0), Some(0.0));
    assert_eq!(shift_on_paper(MAX_COORD, 1.0), Some(0.0));
    assert_eq!(shift_on_paper(MAX_COORD, 2.0), None);
    assert_eq!(shift_on_paper(-MAX_COORD, 2.0), None);
    assert_eq!(shift_on_paper(1.0, f64::INFINITY), None);
    assert_eq!(shift_on_paper(1.0, f64::NAN), None);
}

/// Where the one move of the copies whose pins are at `pins` puts the corner of the page, which is how far it moves everything.
fn moved(pins: &[(f64, f64)], k: f64) -> Option<(f64, f64)> {
    on_paper(pins, k).ok().map(|by| by.apply((0.0, 0.0)))
}

#[test]
fn the_copies_of_a_transfer_go_as_one_with_the_middle_of_their_pins_kept_on_paper() {
    assert_eq!(moved(&[(3.0, 2.0)], 10.0), Some((27.0, 18.0)), "one shape goes with its pin");
    // The middle of the box round the pins is (4, 3), whatever lies inside the box.
    assert_eq!(moved(&[(2.0, 2.0), (6.0, 4.0), (3.0, 2.5)], 10.0), Some((36.0, 27.0)));
    assert_eq!(moved(&[(2.0, 2.0), (6.0, 4.0)], 0.5), Some((-2.0, -1.5)));
    assert_eq!(moved(&[(2.0, 2.0), (6.0, 4.0)], 1.0), Some((0.0, 0.0)), "two pages of one scale move nothing");
    assert_eq!(moved(&[], 10.0), Some((0.0, 0.0)));
    // The middle is within the limit and one shape is not, and the middle itself past it.
    assert_eq!(moved(&[(0.0, 0.0), (MAX_COORD / 4.0, 0.0)], 4.0), Some((MAX_COORD * 0.375, 0.0)));
    assert_eq!(moved(&[(0.0, 0.0), (MAX_COORD * 0.9, 0.0)], 2.0), None);
    assert_eq!(moved(&[(MAX_COORD, 0.0)], 2.0), None);
    assert_eq!(moved(&[(f64::NAN, 0.0)], 2.0), None);
}

/// A shape showing a picture of kind `kind` through a relationship of its page; `held` says whether the picture's part was read.
fn picture(kind: &str, held: bool) -> Shape {
    let media = Media { part: Arc::from("/media/image1.png"), content_type: Arc::from("image/png"), bytes: Arc::from(&b"png"[..]) };
    let data = ForeignData {
        attrs: RawAttrs::from_pairs([("ForeignType", kind)]),
        rel_id: Some(Arc::from("rId1")),
        picture: held.then(|| Arc::new(media)),
        ..ForeignData::default()
    };
    Shape { id: 7, foreign: Some(Arc::new(data)), ..Shape::default() }
}

#[test]
fn a_transferred_picture_lets_go_of_its_pages_relationship_and_what_cannot_move_is_refused_in_words() {
    let mut shape = picture("Bitmap", true);
    unbind_page_relationships(&mut shape, true).unwrap();
    let data = shape.foreign.as_ref().unwrap();
    assert!(data.rel_id.is_none(), "the new page gives it a relationship of its own when the drawing is saved");
    assert!(data.picture.is_some(), "the picture goes with it");
    // A paste or a duplicate on the same page keeps it.
    let mut kept = picture("Bitmap", true);
    unbind_page_relationships(&mut kept, false).unwrap();
    assert!(kept.foreign.as_ref().unwrap().rel_id.is_some());
    // An embedded object, ink, and a picture whose part was not read cannot move.
    for (kind, held) in [("Object", true), ("Ink", true), ("Bitmap", false)] {
        let mut shape = picture(kind, held);
        let refused = unbind_page_relationships(&mut shape, true).unwrap_err();
        assert!(refused.message.contains("cannot move to another page"), "{kind}, held {held}: {}", refused.message);
        assert!(shape.foreign.as_ref().unwrap().rel_id.is_some(), "{kind}: a refusal changes nothing");
    }
    // A shape with no picture has nothing to let go of.
    let mut plain = Shape::default();
    unbind_page_relationships(&mut plain, true).unwrap();
    assert_eq!(plain, Shape::default());
}
