//! Faces whose glyphs are pictures (public issue 20). A colour emoji face holds its glyphs as bitmaps (`sbix`,
//! `CBDT`, `EBDT`) and keeps a blank outline for each, or none at all. The renderer draws outlines only, so a fallback that picks such a
//! face for a letter draws nothing there and says nothing of it. The search for a fallback passes over a face whose glyph for a letter
//! has no outline, and a letter that only such faces have is one no face draws.
//!
//! Every face here is built in code (`synth`), with a picture table of our own making: no installed font is read.

use diacraft_fonts::synth::SynthFont;
use diacraft_fonts::{Cover, FontDb};

use crate::only;

/// A check mark and a cross that a colour emoji face holds and no bundled face has (the DejaVu Sans every build carries draws the
/// heavy check mark and the heavy ballot X, U+2714 and U+2718, which public issue 20 named and these tests used before).
const CHECK: char = '\u{2705}';
const CROSS: char = '\u{274C}';

/// A face whose two marks are pictures with blank outlines, as a colour emoji face's are.
fn pictures() -> SynthFont {
    SynthFont::new("Picture Marks").chars("ab", 500).pictures("\u{2705}\u{274C}", 800)
}

/// A face with an outline for the check mark and nothing for the cross.
fn outlines() -> SynthFont {
    SynthFont::new("Outline Marks").chars("\u{2705}", 700)
}

fn family(db: &FontDb, c: char) -> Option<String> {
    db.covering(&[c]).map(|f| f.family().to_owned())
}

#[test]
fn a_face_that_has_only_a_picture_of_the_glyph_is_passed_over_for_one_that_has_its_outline() {
    // The picture face is added first, so it is the first the search looks at.
    let db = only(&[pictures(), outlines()]);
    assert_eq!(family(&db, CHECK).as_deref(), Some("Outline Marks"));
}

#[test]
fn a_letter_only_picture_faces_have_is_one_no_face_draws() {
    let db = only(&[pictures(), outlines()]);
    assert!(matches!(db.covering_checked(&[CROSS]), Cover::Missing), "no face has an outline for the cross");
    assert!(matches!(db.covering_checked(&[CROSS]), Cover::Missing), "asked again, the same answer");
}

#[test]
fn a_face_with_no_outline_tables_at_all_is_passed_over_too() {
    // A bitmap-only face with no `glyf`, `loca` or `CFF`: added from memory, it is a face, and it draws nothing.
    let mut bare = pictures();
    bare.omit_outlines = true;
    let db = only(&[bare, outlines()]);
    assert_eq!(family(&db, CHECK).as_deref(), Some("Outline Marks"));
    assert!(db.covering(&[CROSS]).is_none());
}

#[test]
fn a_face_with_outlines_and_pictures_is_used_where_it_has_the_outline() {
    // The check mark has an outline and a picture in this face: it has outlines, and it is the first face, so it is the one used.
    let both = SynthFont::new("Both Kinds").outlined_pictures("\u{2705}", 800).pictures("\u{274C}", 800);
    let db = only(&[both, outlines()]);
    assert_eq!(family(&db, CHECK).as_deref(), Some("Both Kinds"));
    assert!(db.covering(&[CROSS]).is_none(), "its cross is a picture only");
}

#[test]
fn a_cluster_needs_an_outline_for_every_letter() {
    let db = only(&[pictures(), SynthFont::new("Outline A And Check").chars("a\u{2705}", 600)]);
    assert_eq!(db.covering(&['a', CHECK]).map(|f| f.family().to_owned()).as_deref(), Some("Outline A And Check"));
    assert_eq!(db.covering(&['a']).map(|f| f.family().to_owned()).as_deref(), Some("Picture Marks"), "its letters have outlines");
}

#[test]
fn faces_with_no_picture_table_keep_their_blank_glyphs_and_their_order() {
    // A face with no picture table draws what it maps: a blank glyph is a blank (U+2800, the blank Braille pattern, is no space to
    // Unicode), so the search answers as it always did.
    let mut blank = SynthFont::new("Blank Braille");
    blank.glyphs.push(diacraft_fonts::synth::GlyphSpec { ch: '\u{2800}', advance: 600, outline: false, picture: false });
    let db = only(&[blank, SynthFont::new("Drawn Braille").chars("\u{2800}", 600)]);
    assert_eq!(family(&db, '\u{2800}').as_deref(), Some("Blank Braille"));
}

#[test]
fn the_choice_is_the_same_in_every_database_and_is_searched_once() {
    let first = only(&[pictures(), outlines()]);
    let second = only(&[pictures(), outlines()]);
    assert_eq!(family(&first, CHECK), family(&second, CHECK));
    let searches = first.cover_searches();
    assert_eq!(family(&first, CHECK).as_deref(), Some("Outline Marks"));
    assert_eq!(first.cover_searches(), searches, "the answer is remembered");
}

#[test]
fn a_face_says_whether_it_holds_pictures_and_which_letters_it_draws() {
    let face = only(&[pictures()]).pick("Picture Marks", crate::REGULAR);
    assert_eq!(face.family(), "Picture Marks");
    assert!(face.has_pictures());
    assert!(face.covers(CHECK) && !face.draws(CHECK), "mapped, with no outline");
    assert!(face.draws('a'));
    let plain = only(&[outlines()]).pick("Outline Marks", crate::REGULAR);
    assert!(!plain.has_pictures() && plain.draws(CHECK) && !plain.draws(CROSS));
}

#[test]
fn a_picture_face_read_from_a_folder_is_passed_over_as_one_added_from_memory_is() {
    // A face read from a folder is catalogued from its `cmap` alone, and only a file with an outline table is listed: a colour face keeps
    // `glyf` and `loca` with a blank glyph for each picture, so it is listed, and its glyphs are looked at when it is loaded. The folder is
    // read in the order of its file names, so the picture face is looked at first.
    let d = crate::boundaries::Dir::new("pictures");
    d.write("a-pictures.ttf", &pictures().build());
    d.write("b-outlines.ttf", &outlines().build());
    let db = d.db();
    assert!(db.has_family("Picture Marks"), "the picture face is catalogued");
    assert_eq!(family(&db, CHECK).as_deref(), Some("Outline Marks"));
    assert!(matches!(db.covering_checked(&[CROSS]), Cover::Missing));
    // The folder's database holds the bundled faces too, which say they have Latin and so come first for `a`: the face itself says it.
    let face = db.pick("Picture Marks", crate::REGULAR);
    assert!(face.has_pictures() && face.draws('a') && !face.draws(CHECK), "its letters with outlines are drawn, its pictures are not");
}

// The colour emoji face of a Mac keeps, beside each picture, a `glyf` outline of two contours of one point each at
// the corners of the glyph's box. The reader gives those points as a path, which is not empty and encloses no area: the renderer fills it
// with nothing. The first fix asked only whether the path was empty, so the face was still picked for the check mark, and the PNG left a
// gap there with no note. The faces below are built in code the same way (a 26-byte glyph of two one-point contours, and an `sbix` strike).

/// A face shaped as the Mac's colour emoji face is: the check mark is a picture whose outline is two points, and the cross is not in it.
fn point_pictures() -> SynthFont {
    SynthFont::new("Point Marks").chars("ab", 500).point_pictures("\u{2705}", 800)
}

/// A face with outlines for both marks, as a monospaced face on that Mac has.
fn both_outlines() -> SynthFont {
    SynthFont::new("Outline Both").chars("\u{2705}\u{274C}", 600)
}

#[test]
fn a_picture_whose_outline_is_points_with_no_area_is_passed_over_for_one_with_a_real_outline() {
    // The point face is added first, so it is the first the search looks at; the cross is only in the outline face.
    let db = only(&[point_pictures(), both_outlines()]);
    assert_eq!(family(&db, CHECK).as_deref(), Some("Outline Both"), "the check mark in the face that draws it");
    assert_eq!(family(&db, CROSS).as_deref(), Some("Outline Both"));
}

#[test]
fn a_mark_only_a_face_of_point_outlines_has_is_one_no_face_draws() {
    let db = only(&[point_pictures(), SynthFont::new("Outline Cross").chars("\u{274C}", 600)]);
    assert!(matches!(db.covering_checked(&[CHECK]), Cover::Missing), "the points draw nothing, so no face draws the check mark");
}

#[test]
fn a_point_outline_is_a_path_the_face_does_not_draw() {
    let face = only(&[point_pictures()]).pick("Point Marks", crate::REGULAR);
    assert!(face.has_pictures() && face.covers(CHECK));
    let outline = face.outline_glyph(face.glyph_for(CHECK));
    // The trap: the reader gives the two points as a path that is not empty.
    assert!(matches!(&outline, diacraft_fonts::Outline::Drawn(path) if !path.elements().is_empty()), "{outline:?}");
    assert!(!face.draws(CHECK), "two points enclose no area: nothing is drawn");
    assert!(face.draws('a'), "its letters have real outlines");
}

#[test]
fn a_point_picture_face_read_from_a_collection_in_a_folder_is_passed_over() {
    // As on the Mac: the colour face is the first face of a collection of two (the second its twin for the interface), and the folder's file
    // that sorts first; the outline face is a collection too.
    let emoji = point_pictures().build();
    let mut twin = point_pictures();
    twin.family = "Point Marks UI".to_owned();
    let twin = twin.build();
    let d = crate::boundaries::Dir::new("pointpictures");
    d.write("a-emoji.ttc", &crate::add::collection(&[&emoji, &twin]));
    d.write("b-outlines.ttc", &crate::add::collection(&[&both_outlines().build()]));
    let db = d.db();
    assert!(db.has_family("Point Marks") && db.has_family("Point Marks UI"), "both faces of the collection are catalogued");
    assert_eq!(family(&db, CHECK).as_deref(), Some("Outline Both"));
    let face = db.pick("Point Marks", crate::REGULAR);
    assert!(face.has_pictures() && !face.draws(CHECK), "the face read from the collection says the same");
}

/// A path of straight contours, each a list of points, every contour closed.
fn contours(points: &[&[(f64, f64)]]) -> diacraft_fonts::Outline {
    let mut path = diacraft_fonts::BezPath::new();
    for contour in points {
        for (i, p) in contour.iter().enumerate() {
            if i == 0 { path.move_to(*p) } else { path.line_to(*p) }
        }
        path.close_path();
    }
    diacraft_fonts::Outline::Drawn(path)
}

#[test]
fn an_outline_has_ink_only_where_a_contour_encloses_an_area() {
    use diacraft_fonts::Outline;
    // The Mac's place-holder: two contours of one point each, at the corners of the glyph's box.
    assert!(!contours(&[&[(1.0, 0.0)], &[(801.0, 800.0)]]).has_ink());
    // A line from one corner to the other, and points on one line, enclose nothing either.
    assert!(!contours(&[&[(1.0, 0.0), (801.0, 800.0)]]).has_ink());
    assert!(!contours(&[&[(0.0, 0.0), (400.0, 400.0), (800.0, 800.0)]]).has_ink());
    assert!(!Outline::Blank.has_ink() && !Outline::Broken.has_ink());
    // A triangle, either way round, and a ring of two contours drawn in opposite directions, have ink.
    assert!(contours(&[&[(0.0, 0.0), (10.0, 0.0), (0.0, 10.0)]]).has_ink());
    assert!(contours(&[&[(0.0, 0.0), (0.0, 10.0), (10.0, 0.0)]]).has_ink());
    let ring = contours(&[&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)], &[(2.0, 2.0), (2.0, 8.0), (8.0, 8.0), (8.0, 2.0)]]);
    assert!(ring.has_ink());
    assert_eq!(ring.contour_areas(8), vec![100.0, -36.0], "each contour's area, signed by its direction");
    // Points with ink after points without: the glyph has ink.
    assert!(contours(&[&[(1.0, 0.0)], &[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)]]).has_ink());
    // A curve encloses the area between it and its chord.
    let mut bowl = diacraft_fonts::BezPath::new();
    bowl.move_to((0.0, 0.0));
    bowl.quad_to((50.0, 100.0), (100.0, 0.0));
    bowl.close_path();
    assert!(Outline::Drawn(bowl).has_ink());
}

#[test]
fn a_bow_tie_has_ink_and_a_shape_drawn_back_over_itself_has_none() {
    // A bow-tie: its two lobes turn opposite ways, so their signed areas cancel, and a nonzero fill paints both.
    let bow_tie = contours(&[&[(0.0, 0.0), (10.0, 10.0), (10.0, 0.0), (0.0, 10.0)]]);
    assert_eq!(bow_tie.contour_areas(8), vec![0.0], "the signed areas cancel");
    assert!(bow_tie.has_ink());
    // A triangle drawn and then drawn back the other way winds round no place: nothing is filled.
    assert!(!contours(&[&[(0.0, 0.0), (10.0, 0.0), (0.0, 10.0), (0.0, 0.0), (0.0, 10.0), (10.0, 0.0)]]).has_ink());
}

#[test]
fn a_contour_too_long_to_be_looked_at_is_not_judged_by_its_start() {
    // A zigzag drawn out and then back over itself, 6,001 points in one contour: it encloses nothing. A part of it, closed, would.
    let out = (0..=3_000).map(|i| (f64::from(i) * 4.0, f64::from(i % 2) * 100.0));
    let points: Vec<(f64, f64)> = out.clone().chain(out.rev().skip(1)).collect();
    assert_eq!(points.len(), 6_001);
    assert!(!contours(&[&points]).has_ink());
}

#[test]
fn a_curve_drawn_back_over_itself_in_two_halves_winds_round_no_place() {
    use diacraft_fonts::{BezPath, Outline};
    // The way back is the same curve cut in two at its middle, so it lies on the way out exactly: nothing is filled.
    let mut quad = BezPath::new();
    quad.move_to((0.0, 0.0));
    quad.quad_to((500.0, 1000.0), (1000.0, 0.0));
    quad.quad_to((750.0, 500.0), (500.0, 500.0));
    quad.quad_to((250.0, 500.0), (0.0, 0.0));
    quad.close_path();
    assert!(!Outline::Drawn(quad).has_ink());
    // The same of a cubic.
    let mut cubic = BezPath::new();
    cubic.move_to((0.0, 0.0));
    cubic.curve_to((0.0, 800.0), (800.0, 800.0), (800.0, 0.0));
    cubic.curve_to((800.0, 400.0), (600.0, 600.0), (400.0, 600.0));
    cubic.curve_to((200.0, 600.0), (0.0, 400.0), (0.0, 0.0));
    cubic.close_path();
    assert!(!Outline::Drawn(cubic).has_ink());
}

#[test]
fn a_bow_tie_of_curves_has_ink() {
    use diacraft_fonts::{BezPath, Outline};
    // Two lobes of curves that turn opposite ways: their signed areas cancel, and a nonzero fill paints both.
    let mut path = BezPath::new();
    path.move_to((0.0, 0.0));
    path.quad_to((100.0, 200.0), (200.0, 0.0));
    path.quad_to((300.0, -200.0), (400.0, 0.0));
    path.line_to((0.0, 0.0));
    path.close_path();
    let outline = Outline::Drawn(path);
    assert_eq!(outline.contour_areas(8), vec![0.0], "the signed areas cancel");
    assert!(outline.has_ink());
}

#[test]
fn the_glyphs_of_the_point_face_and_of_a_real_outline_say_what_they_draw() {
    let db = only(&[point_pictures(), both_outlines()]);
    let points = db.pick("Point Marks", crate::REGULAR);
    let outline = points.outline_glyph(points.glyph_for(CHECK));
    assert!(!outline.has_ink(), "{outline:?}");
    assert_eq!(outline.contour_areas(8), vec![0.0, 0.0], "two contours, no area");
    assert!(points.table_tags().iter().any(|t| t == "sbix") && points.table_tags().iter().any(|t| t == "glyf"));
    let real = db.pick("Outline Both", crate::REGULAR);
    assert!(real.outline_glyph(real.glyph_for(CHECK)).has_ink());
}
