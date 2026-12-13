//! The namespace that builds made before the first public release wrote, `urn:io.github.one_bit.diacraft:extension`, is **not DiaCraft's** (the owner's ruling of
//! 2026-12-05: no compatibility with older DiaCraft before 1.0.0). Data in it is what a part of that name holds that DiaCraft does not read: it is left as the file has it.

use diacraft_testkit::package::{DIR, PageSpec, VsdxBuilder};
use diacraft_vsdx::{DiacraftPart, OriginalBytes, WriteOptions, write_with};

use crate::read_ok;

const OLD: &str = r#"<SolutionXML Name="DiaCraft"><dc:Data xmlns:dc="urn:io.github.one_bit.diacraft:extension" dc:version="1"><dc:snap dc:strength_grid="40"/></dc:Data></SolutionXML>"#;

#[test]
fn data_in_the_namespace_of_the_builds_before_the_first_release_is_not_read_and_stays_as_it_was() {
    let original = VsdxBuilder::new().page(PageSpec::new(1, "P")).solution("DiaCraft", OLD).build();
    let (doc, report) = read_ok(&original);
    assert!(doc.diacraft.is_none(), "none of it is DiaCraft's data");
    assert!(matches!(report.diacraft, Some(DiacraftPart::Unreadable(_))), "{:?}", report.diacraft);
    let saved = write_with(&doc, Some(&OriginalBytes { bytes: &original, baseline: Some(&doc) }), &WriteOptions::default()).unwrap();
    let name = format!("{DIR}/solutions/solution1.xml");
    let part = |bytes: &[u8]| {
        let package = diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).unwrap();
        package.part(&name).map(<[u8]>::to_vec)
    };
    assert!(part(&original).is_some());
    assert_eq!(part(&saved.bytes), part(&original));
}
