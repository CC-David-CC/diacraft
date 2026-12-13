use super::images::*;
use diacraft_scenejson::{Limits, ReadWork, read_counted};
#[test]
pub(super) fn huge_declared_pixels_refused_before_decode() {
    let mut p = png();
    p[16..20].copy_from_slice(&100_000u32.to_be_bytes());
    p[20..24].copy_from_slice(&100_000u32.to_be_bytes());
    let mut w = ReadWork::default();
    let Err(e) = read_counted(&scene(&[image("a", "pic")], &p, "image/png"), &Limits::default(), &mut w) else {
        panic!("huge pixels admitted");
    };
    assert!(e.to_string().contains("pixel"), "{e}");
    assert!(w.peak_live_bytes < 1_000_000);
}

#[test]
fn a_tiny_bitmap_still_needs_decoder_scratch_before_model_work() {
    let mut w = ReadWork::default();
    let limits = Limits { max_live_bytes: 100_000, ..Default::default() };
    let Err(e) = read_counted(&scene(&[image("a", "pic")], &png(), "image/png"), &limits, &mut w) else {
        panic!("unfunded import admitted");
    };
    assert!(e.words.contains("memory"));
    assert_eq!(w.model_bytes, 0, "refuse at decoder admission before constructing a partial native model");
}
