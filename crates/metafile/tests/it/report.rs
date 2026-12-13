//! The report of what was not drawn in full keeps its details in the order names them, whatever order they happen in.

use diacraft_metafile::{Detail, Report};

#[test]
fn details_stand_in_the_order_of_the_list_whatever_order_they_happened_in() {
    let all = [
        Detail::GdiFallback,
        Detail::EmfPlusMisplaced,
        Detail::RecordSkipped,
        Detail::GlyphIndexText,
        Detail::FontMissing,
        Detail::BitmapUndecodable,
        Detail::CutShort,
        Detail::CapReached,
    ];
    // Every start and a stride that visits all eight, so each detail is noted before and after each other one.
    for start in 0..all.len() {
        for stride in [1, 3, 5, 7] {
            let mut report = Report::default();
            for step in 0..all.len() {
                let detail = all[(start + step * stride) % all.len()];
                report.note(detail, || format!("first of {}", detail.name()));
                report.note_n(detail, 2, || panic!("the words are built for the first time only"));
                report.note_n(detail, 0, || panic!("no occurrence"));
            }
            let found: Vec<(Detail, usize, String)> = report.entries().to_vec();
            let expected: Vec<(Detail, usize, String)> = all.iter().map(|d| (*d, 3, format!("first of {}", d.name()))).collect();
            assert_eq!(found, expected, "start {start}, stride {stride}");
            assert_eq!(report.first(), Some(Detail::GdiFallback));
        }
    }
}
