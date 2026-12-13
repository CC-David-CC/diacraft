//! The theme part of a custom colour set: a copy of a theme part with its colour scheme
//! replaced by the set's nine colours, numbered 65535 with the `UniqueID` of the set's master. The parts are made in code
//! (`diacraft_testkit::theme`); everything of the base that is not a colour of the set must come through.

use diacraft_color::{Rgba, SchemeSlot};
use diacraft_doc::Theme;
use diacraft_testkit::theme::{ThemeXml, colour_variant};
use diacraft_vsdx::{CustomColours, custom_colour_part, read_theme_part};

const GUID: &str = "{11111111-2222-4333-8444-555555555555}";

/// An effect style with XML the reader does not keep.
const RICH: &str = "<a:effectStyle><a:effectLst><a:reflection endPos=\"45000\" algn=\"bl\"/></a:effectLst><a:scene3d><a:camera prst=\"orthographicFront\" zoom=\"80000\"/>\
<a:lightRig rig=\"threePt\" dir=\"t\"/></a:scene3d></a:effectStyle>";

fn rgb(n: u32) -> Rgba {
    let [_, r, g, b] = n.to_be_bytes();
    Rgba { r, g, b, a: 255 }
}

fn colours() -> CustomColours {
    CustomColours {
        dark: rgb(0x000011),
        light: rgb(0xFFFFEE),
        accents: [rgb(0x112233), rgb(0x223344), rgb(0x334455), rgb(0x445566), rgb(0x556677), rgb(0x667788)],
        background: rgb(0xF0F0F0),
    }
}

fn base() -> ThemeXml {
    let mut x = ThemeXml::default();
    x.effects[0] = RICH.to_owned();
    x.colour_variants = Some(vec![colour_variant(None, ["010101"; 7])]);
    x
}

fn read(bytes: &[u8]) -> Theme {
    read_theme_part("theme.xml", bytes)
}

fn slot(t: &Theme, s: SchemeSlot) -> Option<Rgba> {
    t.slot_colour(s)
}

fn check(bytes: &[u8]) -> Theme {
    let t = read(bytes);
    let c = colours();
    let accents = [SchemeSlot::Accent1, SchemeSlot::Accent2, SchemeSlot::Accent3, SchemeSlot::Accent4, SchemeSlot::Accent5, SchemeSlot::Accent6];
    assert_eq!(accents.map(|s| slot(&t, s)), c.accents.map(Some));
    assert_eq!((slot(&t, SchemeSlot::Dk1), slot(&t, SchemeSlot::Lt1)), (Some(c.dark), Some(c.light)));
    assert_eq!(t.entries.background, Some(c.background));
    let id = t.color_scheme_id.clone().unwrap();
    assert_eq!((id.scheme_enum, id.scheme_guid.as_deref()), (65_535, Some(GUID)));
    assert!(t.entries.colour_variants.is_empty());
    t
}

#[test]
fn the_colour_scheme_is_the_sets_and_everything_else_of_the_part_stays() {
    let own = base().xml();
    let made = custom_colour_part(own.as_bytes(), "Harbour & \"Quay\"", GUID, &colours()).unwrap();
    let (t, was) = (check(&made), read(own.as_bytes()));
    for s in [SchemeSlot::Dk2, SchemeSlot::Lt2, SchemeSlot::Hlink, SchemeSlot::FolHlink] {
        assert_eq!(slot(&t, s), slot(&was, s), "{s:?}");
    }
    assert_eq!(t.colors.as_ref().map(|c| c.name.clone()), Some("Harbour & \"Quay\"".to_owned()));
    assert_eq!((&t.entries.effect, &t.entries.connector), (&was.entries.effect, &was.entries.connector));
    assert_eq!((&t.entries.line_ex, &t.entries.connector_line_ex), (&was.entries.line_ex, &was.entries.connector_line_ex));
    assert_eq!(
        (&t.entries.fill_props, &t.entries.fonts, &t.entries.connector_fonts),
        (&was.entries.fill_props, &was.entries.fonts, &was.entries.connector_fonts)
    );
    assert_eq!(t.entries.style_variants, was.entries.style_variants);
    assert_eq!((&t.theme_scheme_id, &t.font_scheme_id), (&was.theme_scheme_id, &was.font_scheme_id));
    assert_eq!((&t.effect_scheme_id, &t.connector_scheme_id), (&was.effect_scheme_id, &was.connector_scheme_id));
    let text = String::from_utf8(made).unwrap();
    for kept in ["<a:reflection endPos=\"45000\"", "zoom=\"80000\"", "objectDefaults", "extraClrSchemeLst", "name=\"Composed\""] {
        assert!(text.contains(kept), "{kept}: {text}");
    }
    assert!(!text.contains("variationClrScheme"), "{text}");
}

#[test]
fn a_part_made_again_from_its_copy_takes_the_new_colours_and_the_same_bytes_for_the_same() {
    let once = custom_colour_part(base().xml().as_bytes(), "A", GUID, &colours()).unwrap();
    let again = custom_colour_part(&once, "A", GUID, &colours()).unwrap();
    assert_eq!(once, again);
    let mut other = colours();
    other.accents[2] = rgb(0xABCDEF);
    let changed = custom_colour_part(&once, "B", GUID, &other).unwrap();
    assert_eq!(slot(&read(&changed), SchemeSlot::Accent3), Some(rgb(0xABCDEF)));
}

#[test]
fn a_part_with_no_background_and_no_number_is_given_them_whatever_prefix_it_uses() {
    let bare = "<d:theme xmlns:d=\"http://schemas.openxmlformats.org/drawingml/2006/main\" name=\"T\"><d:themeElements><d:clrScheme name=\"C\">\
<d:dk1><d:sysClr val=\"windowText\" lastClr=\"000000\"/></d:dk1><d:lt1><d:srgbClr val=\"FFFFFF\"/></d:lt1><d:dk2><d:srgbClr val=\"010101\"/></d:dk2>\
<d:lt2><d:srgbClr val=\"020202\"/></d:lt2><d:accent1><d:srgbClr val=\"030303\"/></d:accent1><d:accent2><d:srgbClr val=\"040404\"/></d:accent2>\
<d:accent3><d:srgbClr val=\"050505\"/></d:accent3><d:accent4><d:srgbClr val=\"060606\"/></d:accent4><d:accent5><d:srgbClr val=\"070707\"/></d:accent5>\
<d:accent6><d:srgbClr val=\"080808\"/></d:accent6><d:hlink><d:srgbClr val=\"090909\"/></d:hlink><d:folHlink><d:srgbClr val=\"0A0A0A\"/></d:folHlink>\
</d:clrScheme></d:themeElements></d:theme>";
    let made = custom_colour_part(bare.as_bytes(), "Bare", GUID, &colours()).unwrap();
    let t = check(&made);
    assert_eq!(slot(&t, SchemeSlot::Dk2), Some(rgb(0x010101)));
}

#[test]
fn a_part_that_cannot_hold_a_set_is_refused() {
    for bytes in [&b"not xml"[..], b"<a:other xmlns:a=\"x\"/>", b"<a:theme xmlns:a=\"x\"><a:themeElements/></a:theme>"] {
        assert!(custom_colour_part(bytes, "A", GUID, &colours()).is_err(), "{}", String::from_utf8_lossy(bytes));
    }
}
