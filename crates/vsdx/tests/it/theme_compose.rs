//! A composite theme part: one part that keeps a theme and carries the effect lists, or the
//! connector lists, of another. The parts are made in code (`diacraft_testkit::theme`), with a bevel, a reflection and other XML the reader does
//! not keep, which must come through.

use diacraft_doc::Theme;
use diacraft_testkit::theme::{ThemeXml, colour_variant, line_style, ln, solid, srgb_clr};
use diacraft_vsdx::{compose_colour_scheme, compose_theme_part, read_theme_part};

const PART: &str = "/theme/theme1.xml";

/// An effect style with everything the model keeps and some it does not: a camera's field of view and zoom, a backdrop, and an extension.
const RICH: &str = "<a:effectStyle><a:effectLst><a:reflection blurRad=\"6350\" stA=\"52000\" endPos=\"45000\" dist=\"60007\" dir=\"5400000\" sy=\"-100000\" algn=\"bl\" rotWithShape=\"0\"/>\
<a:softEdge rad=\"31750\"/></a:effectLst><a:scene3d><a:camera prst=\"orthographicFront\" fov=\"5400000\" zoom=\"80000\"/><a:lightRig rig=\"threePt\" dir=\"t\"/>\
<a:backdrop><a:anchor x=\"1\" y=\"2\" z=\"3\"/><a:norm dx=\"1\" dy=\"0\" dz=\"0\"/><a:up dx=\"0\" dy=\"1\" dz=\"0\"/></a:backdrop></a:scene3d>\
<a:sp3d prstMaterial=\"metal\"><a:bevelT w=\"63500\" h=\"25400\" prst=\"angle\"/><a:extLst><a:ext uri=\"{0F0F0F0F-0000-4000-8000-000000000001}\"><x:note xmlns:x=\"urn:test:kept\">kept</x:note></a:ext></a:extLst></a:sp3d></a:effectStyle>";

/// The base: schemes all 40, its first effect style the rich one.
fn base() -> ThemeXml {
    let mut x = ThemeXml::default();
    x.effects[0] = RICH.to_owned();
    x
}

/// The donor: schemes all 41, every list with a value the base does not hold.
fn donor() -> ThemeXml {
    let ph = "<a:schemeClr val=\"phClr\"/>";
    let mut x = ThemeXml { scheme: 41, ..ThemeXml::default() };
    x.fills[0] = solid(&srgb_clr("102030", &[]));
    x.lines[0] = ln(11111, "rnd", &solid(ph), "dash");
    x.effects[1] =
        "<a:effectStyle><a:effectLst><a:glow rad=\"101600\"><a:schemeClr val=\"phClr\"/></a:glow></a:effectLst></a:effectStyle>".to_owned();
    x.connector_fills[0] = solid(&srgb_clr("405060", &[]));
    x.connector_lines[0] = ln(22222, "sq", &solid(ph), "sysDot");
    x.connector_effects[0] = RICH.to_owned();
    x.line_styles[1] = line_style(11, 0, 2, 0, 2, 7);
    x.connector_line_styles[1] = line_style(22, 0, 2, 4, 2, 8);
    x.fill_props[0] = "<vt:fillProps pattern=\"7\"/>".to_owned();
    x.fonts[0] = "<vt:fontProps style=\"1\"/>".to_owned();
    x.connector_fonts[0] = "<vt:fontProps style=\"2\"/>".to_owned();
    x
}

fn read(bytes: &[u8]) -> Theme {
    read_theme_part(PART, bytes)
}

/// The numbers of the colour, font, effect, connector and primary schemes.
fn numbers(t: &Theme) -> [u32; 5] {
    [&t.color_scheme_id, &t.font_scheme_id, &t.effect_scheme_id, &t.connector_scheme_id, &t.theme_scheme_id]
        .map(|id| id.as_ref().map_or(0, |i| i.scheme_enum))
}

/// What the effect scheme of `t` holds: its lists, its line extensions, its fill properties and its font styles.
fn effect_half(t: &Theme) -> impl PartialEq + std::fmt::Debug + '_ {
    (&t.entries.effect, &t.entries.line_ex, &t.entries.fill_props, &t.entries.fonts)
}

fn connector_half(t: &Theme) -> impl PartialEq + std::fmt::Debug + '_ {
    (&t.entries.connector, &t.entries.connector_line_ex, &t.entries.connector_fonts)
}

/// What no composite changes: the colours, the typefaces, the background and the variants.
fn rest(t: &Theme) -> impl PartialEq + std::fmt::Debug + '_ {
    (&t.colors, &t.major_font, &t.minor_font, t.entries.background, &t.entries.colour_variants, &t.entries.style_variants)
}

/// The XML of the one element `name` of the part (the first), start tag to end tag.
fn element(bytes: &[u8], name: &str) -> String {
    let text = String::from_utf8(bytes.to_vec()).unwrap();
    let start = text.find(&format!("<{name}")).unwrap_or_else(|| panic!("no {name} in {text}"));
    let end = text[start..].find(&format!("</{name}>")).unwrap_or_else(|| panic!("no end of {name}"));
    text[start..start + end].to_owned()
}

#[test]
fn connectors_taken_from_another_part_leave_every_element_of_the_effect_lists_as_it_was_written() {
    // The page keeps its own effects: a reflection, a bevel and the XML the reader does not keep (a camera's zoom, a backdrop, an extension).
    let (base, donor) = (base().xml(), donor().xml());
    let made = compose_theme_part(base.as_bytes(), None, Some(donor.as_bytes())).unwrap();
    // The same part with nothing taken from another, as the XML writer spells it (an element with nothing in it is one tag).
    let unchanged = compose_theme_part(base.as_bytes(), None, None).unwrap();
    assert_eq!(element(&made, "a:fmtScheme"), element(&unchanged, "a:fmtScheme"), "the effect lists, as they were");
    for kept in ["zoom=\"80000\"", "<a:backdrop>", "<a:bevelT w=\"63500\"", "kept</x:note>", "<a:reflection blurRad=\"6350\""] {
        assert!(element(&made, "a:fmtScheme").contains(kept), "{kept}");
    }
    let (was, from, now) = (read(base.as_bytes()), read(donor.as_bytes()), read(&made));
    assert_eq!(numbers(&now), [40, 40, 40, 41, 40], "the connector scheme alone is the donor's");
    assert_eq!(connector_half(&now), connector_half(&from));
    assert_eq!(effect_half(&now), effect_half(&was));
    assert_eq!(rest(&now), rest(&was));
}

#[test]
fn effects_taken_from_another_part_bring_every_element_of_its_lists() {
    let (base, mut with_rich) = (base().xml(), donor());
    with_rich.effects[0] = RICH.to_owned();
    let donor = with_rich.xml();
    let made = compose_theme_part(ThemeXml::default().xml().as_bytes(), Some(donor.as_bytes()), None).unwrap();
    let text = String::from_utf8(made.clone()).unwrap();
    for kept in ["zoom=\"80000\"", "<a:backdrop>", "<a:bevelT w=\"63500\"", "kept</x:note>", "<a:reflection blurRad=\"6350\""] {
        assert!(text.contains(kept), "{kept} came with the effect lists: {text}");
    }
    let (was, from, now) = (read(base.as_bytes()), read(donor.as_bytes()), read(&made));
    assert_eq!(numbers(&now), [40, 40, 41, 40, 40], "the effect scheme alone is the donor's");
    assert_eq!(effect_half(&now), effect_half(&from));
    assert_eq!(connector_half(&now), connector_half(&was));
    assert_eq!(rest(&now), rest(&was));
}

#[test]
fn both_halves_can_be_taken_at_once_from_two_parts() {
    let effects = donor().xml();
    let connectors = ThemeXml { scheme: 42, connector_lines: vec![ln(33333, "flat", "<a:noFill/>", "solid")], ..ThemeXml::default() }.xml();
    let made = compose_theme_part(base().xml().as_bytes(), Some(effects.as_bytes()), Some(connectors.as_bytes())).unwrap();
    let now = read(&made);
    assert_eq!(numbers(&now), [40, 40, 41, 42, 40]);
    let (shapes, lines) = (read(effects.as_bytes()), read(connectors.as_bytes()));
    assert_eq!(effect_half(&now), effect_half(&shapes));
    assert_eq!(connector_half(&now), connector_half(&lines));
}

#[test]
fn the_namespaces_a_donor_declares_above_the_copied_elements_come_with_them() {
    // This donor writes DrawingML with the prefix `d`, declared on its root, as the VSDX extensions' prefix is: neither is declared on the
    // elements that are copied. A composite that lost a declaration would leave the extensions unread.
    let donor = donor().xml().replace("<a:", "<d:").replace("</a:", "</d:").replace("xmlns:a=", "xmlns:d=");
    let made = compose_theme_part(base().xml().as_bytes(), Some(donor.as_bytes()), Some(donor.as_bytes())).unwrap();
    let now = read(&made);
    let from = read(donor.as_bytes());
    assert_eq!(numbers(&now), [40, 40, 41, 41, 40]);
    assert_eq!(effect_half(&now), effect_half(&from));
    assert_eq!(connector_half(&now), connector_half(&from));
    assert!(String::from_utf8(made).unwrap().contains("xmlns:d=\"http://schemas.openxmlformats.org/drawingml/2006/main\""));
}

#[test]
fn a_part_with_none_of_the_extensions_is_given_the_donors() {
    // A theme part another program made: colours, fonts and the format scheme, and no `vt:` extension at all.
    let full = base().xml();
    let start = full.rfind("<a:extLst>").unwrap();
    let end = full.find("</a:themeElements>").unwrap();
    let bare = format!("{}{}", &full[..start], &full[end..]);
    assert_eq!(numbers(&read(bare.as_bytes())), [40, 40, 0, 0, 0], "no effect, connector or primary number");
    let donor = donor().xml();
    let made = compose_theme_part(bare.as_bytes(), Some(donor.as_bytes()), Some(donor.as_bytes())).unwrap();
    let now = read(&made);
    let from = read(donor.as_bytes());
    assert_eq!(numbers(&now), [40, 40, 41, 41, 0]);
    assert_eq!(effect_half(&now), effect_half(&from));
    assert_eq!(connector_half(&now), connector_half(&from));
}

#[test]
fn the_prolog_of_the_base_part_stays() {
    let base = format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!-- made elsewhere -->\n{}", base().xml());
    let made = compose_theme_part(base.as_bytes(), None, Some(donor().xml().as_bytes())).unwrap();
    assert!(made.starts_with(b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!-- made elsewhere -->\n<a:theme"), "{}", String::from_utf8_lossy(&made));
}

#[test]
fn what_is_no_theme_part_is_refused_in_words() {
    let good = base().xml();
    for (base, donor) in [("<x/>", good.as_str()), (good.as_str(), "<x/>"), ("not xml", good.as_str()), (good.as_str(), "")] {
        let e = compose_theme_part(base.as_bytes(), Some(donor.as_bytes()), None).unwrap_err();
        assert!(e.to_string().contains("theme"), "{e}");
    }
}

// ---- the colour scheme of a colour set -----------------------------------------------------------------------------------------

/// A donor of colours: schemes all 41, other slots, background and colour variants.
fn painter() -> ThemeXml {
    let colours = ["010101", "020202", "030303", "040404", "050505", "060606", "070707", "080808", "090909", "0A0A0A", "0B0B0B", "0C0C0C"];
    let variant = colour_variant(None, ["111111", "222222", "333333", "444444", "555555", "666666", "777777"]);
    ThemeXml { scheme: 41, colours, background: "ABCDEF", colour_variants: Some(vec![variant]), ..ThemeXml::default() }
}

#[test]
fn the_colour_scheme_of_another_part_replaces_the_bases_whole_and_nothing_else() {
    let (base, donor) = (base().xml(), painter().xml());
    let made = compose_colour_scheme(base.as_bytes(), donor.as_bytes()).unwrap();
    let unchanged = compose_theme_part(base.as_bytes(), None, None).unwrap();
    let (was, from, now) = (read(base.as_bytes()), read(donor.as_bytes()), read(&made));
    assert_eq!(numbers(&now), [41, 40, 40, 40, 40], "the colour scheme's number alone is the donor's");
    let colour_scheme = |t: &Theme| (t.color_scheme_id.clone(), t.slots, t.colors.clone(), t.entries.background, t.entries.colour_variants.clone());
    assert_eq!(colour_scheme(&now), colour_scheme(&from));
    assert_eq!((&now.major_font, &now.minor_font, &now.entries.style_variants), (&was.major_font, &was.minor_font, &was.entries.style_variants));
    assert_eq!(effect_half(&now), effect_half(&was));
    assert_eq!(connector_half(&now), connector_half(&was));
    assert_eq!(element(&made, "a:fmtScheme"), element(&unchanged, "a:fmtScheme"), "what the reader does not keep stays");
}

#[test]
fn a_colour_scheme_written_with_other_prefixes_keeps_its_namespaces() {
    let donor = painter().xml().replace("<a:", "<d:").replace("</a:", "</d:").replace("xmlns:a=", "xmlns:d=");
    let made = compose_colour_scheme(base().xml().as_bytes(), donor.as_bytes()).unwrap();
    let (from, now) = (read(donor.as_bytes()), read(&made));
    assert_eq!((now.color_scheme_id.clone(), now.slots, now.entries.background), (from.color_scheme_id, from.slots, from.entries.background));
    assert_eq!(now.entries.colour_variants, from.entries.colour_variants);
}

#[test]
fn a_part_with_no_colour_scheme_to_give_or_take_is_refused_in_words() {
    let good = base().xml();
    let bare = "<a:theme xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\"><a:themeElements/></a:theme>";
    for (base, donor) in [(good.as_str(), bare), ("<x/>", good.as_str()), (good.as_str(), "not xml")] {
        let e = compose_colour_scheme(base.as_bytes(), donor.as_bytes()).unwrap_err();
        assert!(e.to_string().contains("theme"), "{e}");
    }
    // A base with no colour scheme is given the donor's.
    let made = compose_colour_scheme(bare.as_bytes(), painter().xml().as_bytes()).unwrap();
    assert_eq!(numbers(&read(&made))[0], 41);
}
