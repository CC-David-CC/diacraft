//! A bevel and a 3-D turn **written as ODF's extrusion** in an `.odg` (the extrusion and
//! `draw:secondary-fill-color` rows; the owner's ruling (b)). The extrusion is LibreOffice's way to see the depth and the turn; DiaCraft reads its own cells from its own data, as before.
//!
//! So is a bevel or a turn the shape **takes from its theme, its master or its style sheet**, which puts no cell into the shape.
//!
//! The signs of the angles, of the skew and of the light, and the viewpoint's axes, wait for a measurement (`crates/odg/src/extrusion.rs`, `provisional`): the numbers here are the provisional ones.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Sheet, Style, Value};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::alt_text_files::reopened;
use crate::odg_build::{Dir, Drawing, content_of, open_bytes_in};
use crate::{blank_session, run};

/// The effect cells a bevel and a 3-D turn have, which a drawing must give back as it held them.
const EFFECT_CELLS: [&str; 20] = [
    "BevelTopType",
    "BevelTopWidth",
    "BevelTopHeight",
    "BevelBottomType",
    "BevelBottomWidth",
    "BevelBottomHeight",
    "BevelDepthColor",
    "BevelDepthSize",
    "BevelContourColor",
    "BevelContourSize",
    "BevelMaterialType",
    "BevelLightingType",
    "BevelLightingAngle",
    "RotationType",
    "RotationXAngle",
    "RotationYAngle",
    "RotationZAngle",
    "Perspective",
    "KeepTextFlat",
    "DistanceFromGround",
];

/// Sets the cell `name` of `sheet` to the constant `value`.
pub(crate) fn put(sheet: &mut Sheet, name: &str, value: impl ToString) {
    sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(&value.to_string())));
}

/// Runs `edit` on the sheet of the first shape of the first foreground page (a drawing read from an `.odg` has page ids of its own).
pub(crate) fn edit_first(s: &mut Session, edit: impl FnOnce(&mut Sheet)) {
    s.edit("test: effect cells", |d| {
        let at = d.pages.iter().position(|p| !p.background).unwrap();
        let page = Arc::make_mut(d.pages.get_mut(at).unwrap());
        let shape = Arc::make_mut(page.shapes.get_mut(0).unwrap());
        edit(Arc::make_mut(&mut shape.sheet));
        Ok(())
    })
    .unwrap();
}

/// What the first shape of the drawing holds of the effect cells, a number to nine places.
pub(crate) fn effects(s: &Session) -> Vec<String> {
    let d = s.document().unwrap();
    let shape = d.pages.iter().find(|p| !p.background).unwrap().shapes.iter().next().unwrap();
    EFFECT_CELLS
        .iter()
        .map(|name| {
            let Some(c) = shape.sheet.cell(name) else { return format!("{name}: none") };
            let value = c.value.as_ref().map(|v| match v.number() {
                Some(x) => format!("{:.9}", x + 0.0),
                None => v.text().to_ascii_lowercase(),
            });
            format!("{name}: {value:?}")
        })
        .collect()
}

/// A 2 in by 1 in rectangle of a new drawing.
fn rectangle() -> (Session, u32) {
    let mut s = blank_session();
    let made = run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[2.0, 3.0], [4.0, 4.0]]}));
    let id = crate::edit::id_of(&made);
    (s, id)
}

/// The rectangle, with a contour besides (which no attribute says).
pub(crate) fn v14() -> Session {
    let (mut s, id) = rectangle();
    run(
        &mut s,
        "shape.bevel",
        json!({"ids": [id], "top": "round", "top_width": 6, "top_height": 6, "depth_colour": "#808080", "depth_size": 12, "contour_colour": "#FF0000",
               "contour_size": 2, "material": "metal", "lighting": "three_point", "lighting_angle": 0}),
    );
    edit_first(&mut s, |sheet| {
        put(sheet, "RotationType", 1);
        put(sheet, "RotationXAngle", 30f64.to_radians());
        put(sheet, "RotationYAngle", 10f64.to_radians());
    });
    s
}

/// Saves the drawing as `name` in `dir` and gives the path; the check after the save names nothing.
#[track_caller]
pub(crate) fn save_as(s: &mut Session, dir: &Dir, name: &str) -> String {
    let path = dir.path(name);
    let saved = run(s, "file.save_as", json!({ "path": path }));
    assert_checked(&saved);
    path
}

/// A save whose check names no loss.
#[track_caller]
fn assert_checked(saved: &Json) {
    if let Some(classes) = saved["checked"]["classes"].as_array() {
        assert!(classes.is_empty(), "the check after the save names something: {saved}");
    }
}

pub(crate) fn content(path: &str) -> String {
    content_of(&std::fs::read(path).unwrap())
}

/// The start tag of the one `draw:enhanced-geometry` of `content.xml`.
#[track_caller]
pub(crate) fn geometry(content: &str) -> String {
    assert_eq!(content.matches("<draw:enhanced-geometry").count(), 1, "{content}");
    let from = content.find("<draw:enhanced-geometry").unwrap();
    let to = from + content[from..].find('>').unwrap();
    content[from..=to].to_owned()
}

/// The value of the attribute `name` of the start tag `tag`.
pub(crate) fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let from = tag.find(&format!(" {name}=\""))? + name.len() + 3;
    Some(&tag[from..from + tag[from..].find('"')?])
}

/// The `style:style` element the one custom shape of `content.xml` names.
#[track_caller]
fn shape_style(content: &str) -> String {
    let from = content.find("<draw:custom-shape ").unwrap();
    let tag = &content[from..from + content[from..].find('>').unwrap()];
    let name = attr(tag, "draw:style-name").unwrap();
    let at = content.find(&format!("style:name=\"{name}\"")).unwrap();
    let from = content[..at].rfind("<style:style").unwrap();
    content[from..from + content[from..].find("</style:style>").unwrap()].to_owned()
}

/// The attributes of the extrusion writes, as `name=value`, in a fixed order; an attribute the tag has not is left out.
fn extrusion(tag: &str) -> Vec<String> {
    [
        "draw:extrusion",
        "draw:extrusion-depth",
        "draw:extrusion-rotation-angle",
        "dr3d:projection",
        "draw:extrusion-viewpoint",
        "draw:extrusion-skew",
        "draw:extrusion-color",
        "draw:extrusion-first-light-direction",
        "draw:extrusion-first-light-level",
        "draw:extrusion-first-light-harsh",
        "draw:extrusion-second-light-direction",
        "draw:extrusion-second-light-level",
        "draw:extrusion-brightness",
        "draw:extrusion-metal",
        "draw:extrusion-diffusion",
        "draw:extrusion-specularity",
        "draw:extrusion-shininess",
        "draw:extrusion-light-face",
        "dr3d:shade-mode",
    ]
    .iter()
    .filter_map(|name| attr(tag, name).map(|v| format!("{name}={v}")))
    .collect()
}

/// What the rectangle writes.
const V14: [&str; 17] = [
    "draw:extrusion=true",
    "draw:extrusion-depth=18pt 0",
    "draw:extrusion-rotation-angle=10 30",
    "dr3d:projection=parallel",
    "draw:extrusion-skew=0 45",
    "draw:extrusion-color=true",
    "draw:extrusion-first-light-direction=(-0.5 -0.5 0.707107)",
    "draw:extrusion-first-light-level=75%",
    "draw:extrusion-first-light-harsh=false",
    "draw:extrusion-second-light-level=0%",
    "draw:extrusion-brightness=35%",
    "draw:extrusion-metal=true",
    "draw:extrusion-diffusion=70%",
    "draw:extrusion-specularity=80%",
    "draw:extrusion-shininess=40%",
    "draw:extrusion-light-face=true",
    "dr3d:shade-mode=flat",
];

/// The attributes, the style's secondary colour, nothing for the profile or the contour, the fingerprints, and every effect cell back.
#[test]
fn a_bevel_and_a_turn_of_a_new_drawing_are_written_as_an_extrusion_and_read_back_whole() {
    let mut s = v14();
    let want = effects(&s);
    let dir = Dir::new();
    let path = save_as(&mut s, &dir, "v14.odg");
    let content = content(&path);
    let tag = geometry(&content);
    assert_eq!(extrusion(&tag), V14, "{tag}");
    assert!(!tag.to_ascii_lowercase().contains("#ff0000"), "no contour: {tag}");
    let style = shape_style(&content);
    assert!(style.contains("draw:secondary-fill-color=\"#808080\""), "{style}");
    for cell in [
        "RotationType",
        "RotationXAngle",
        "RotationYAngle",
        "BevelTopType",
        "BevelDepthSize",
        "BevelDepthColor",
        "BevelMaterialType",
        "BevelLightingType",
    ] {
        assert!(style.contains(&format!("fp-c-{cell}=")), "the fingerprint of {cell}: {style}");
    }
    assert!(!style.contains("fp-c-BevelTopHeight="), "a height stays when the depth changes elsewhere: {style}");
    assert_eq!(effects(&reopened(&path)), want);
}

/// A perspective is written with a viewpoint and no skew; an oblique turn with its corner's skew; a bevel with no turn is seen from the front.
#[test]
fn the_projection_the_viewpoint_and_the_skew_follow_the_rotation_type() {
    let written = |edit: &dyn Fn(&mut Sheet)| {
        let (mut s, _) = rectangle();
        edit_first(&mut s, |sheet| edit(sheet));
        let dir = Dir::new();
        let path = save_as(&mut s, &dir, "turn.odg");
        geometry(&content(&path))
    };
    // A 2 in wide shape seen with 60 degrees: 2 / (2 tan 30) = 1.732051 in.
    let tag = written(&|sheet| {
        put(sheet, "RotationType", 2);
        put(sheet, "Perspective", 60f64.to_radians());
    });
    assert_eq!(attr(&tag, "dr3d:projection"), Some("perspective"), "{tag}");
    assert_eq!(attr(&tag, "draw:extrusion-viewpoint"), Some("(0in 0in 1.732051in)"), "{tag}");
    assert_eq!(attr(&tag, "draw:extrusion-skew"), None, "{tag}");
    // A perspective type with no perspective is parallel, with no shear.
    let tag = written(&|sheet| put(sheet, "RotationType", 2));
    assert_eq!(attr(&tag, "dr3d:projection"), Some("parallel"), "{tag}");
    assert_eq!(attr(&tag, "draw:extrusion-skew"), Some("0 45"), "{tag}");
    assert_eq!(attr(&tag, "draw:extrusion-viewpoint"), None, "{tag}");
    for (kind, skew) in [(3, "50 135"), (4, "50 45"), (5, "50 225"), (6, "50 315")] {
        let tag = written(&|sheet| put(sheet, "RotationType", kind));
        assert_eq!(attr(&tag, "dr3d:projection"), Some("parallel"), "type {kind}: {tag}");
        assert_eq!(attr(&tag, "draw:extrusion-skew"), Some(skew), "type {kind}: {tag}");
    }
    // A bevel with no turn: no turn and no shear, the angles of the cells not applied.
    let tag = written(&|sheet| {
        put(sheet, "BevelBottomType", 3);
        put(sheet, "BevelBottomHeight", 4.0 / 72.0);
        put(sheet, "BevelDepthSize", 10.0 / 72.0);
        put(sheet, "BevelTopHeight", 6.0 / 72.0);
        put(sheet, "RotationXAngle", 1.0);
    });
    assert_eq!(attr(&tag, "draw:extrusion-depth"), Some("14pt 0"), "the top has no type, so its height does not count: {tag}");
    assert_eq!(attr(&tag, "draw:extrusion-rotation-angle"), Some("0 0"), "{tag}");
    assert_eq!(attr(&tag, "draw:extrusion-skew"), Some("0 45"), "{tag}");
    assert_eq!(attr(&tag, "dr3d:projection"), Some("parallel"), "{tag}");
}

/// The light and the material attributes are the tables; the key light turns clockwise with `BevelLightingAngle`.
#[test]
fn the_light_and_the_material_attributes_follow_the_tables() {
    let written = |lighting: u32, angle: f64, material: u32| {
        let (mut s, _) = rectangle();
        edit_first(&mut s, |sheet| {
            put(sheet, "BevelTopType", 1);
            put(sheet, "BevelLightingType", lighting);
            put(sheet, "BevelLightingAngle", angle);
            put(sheet, "BevelMaterialType", material);
        });
        let dir = Dir::new();
        let path = save_as(&mut s, &dir, "light.odg");
        geometry(&content(&path))
    };
    // Two Point, turned a quarter: the upper-left key goes to the upper right, and the upper-right key to the lower right.
    let tag = written(13, 90.0, 8);
    assert_eq!(attr(&tag, "draw:extrusion-first-light-direction"), Some("(0.5 -0.5 0.707107)"), "{tag}");
    assert_eq!(attr(&tag, "draw:extrusion-first-light-level"), Some("50%"), "{tag}");
    assert_eq!(attr(&tag, "draw:extrusion-second-light-direction"), Some("(0.5 0.5 0.707107)"), "{tag}");
    assert_eq!(attr(&tag, "draw:extrusion-second-light-level"), Some("50%"), "{tag}");
    assert_eq!(attr(&tag, "draw:extrusion-brightness"), Some("30%"), "{tag}");
    assert_eq!(attr(&tag, "dr3d:shade-mode"), Some("draft"), "wireframe: {tag}");
    // The flat rig has no key light, and the flat material takes no light on its face.
    let tag = written(12, 0.0, 7);
    assert_eq!(attr(&tag, "draw:extrusion-first-light-level"), Some("0%"), "{tag}");
    assert_eq!(attr(&tag, "draw:extrusion-second-light-level"), Some("0%"), "{tag}");
    assert_eq!(attr(&tag, "draw:extrusion-brightness"), Some("100%"), "{tag}");
    assert_eq!(attr(&tag, "draw:extrusion-light-face"), Some("false"), "{tag}");
    assert_eq!(attr(&tag, "dr3d:shade-mode"), Some("flat"), "{tag}");
    // Harsh, and clear's shares.
    let tag = written(4, 0.0, 11);
    assert_eq!(attr(&tag, "draw:extrusion-first-light-harsh"), Some("true"), "{tag}");
    assert_eq!(attr(&tag, "draw:extrusion-first-light-level"), Some("90%"), "{tag}");
    assert_eq!(attr(&tag, "draw:extrusion-diffusion"), Some("50%"), "{tag}");
    assert_eq!(attr(&tag, "draw:extrusion-specularity"), Some("90%"), "{tag}");
    assert_eq!(attr(&tag, "draw:extrusion-shininess"), Some("60%"), "{tag}");
    assert_eq!(attr(&tag, "draw:extrusion-metal"), Some("false"), "{tag}");
    // No lighting and no material named: no attribute says one, so ODF's own defaults hold.
    let tag = written(0, 0.0, 0);
    for name in [
        "draw:extrusion-first-light-direction",
        "draw:extrusion-first-light-level",
        "draw:extrusion-brightness",
        "draw:extrusion-metal",
        "dr3d:shade-mode",
    ] {
        assert_eq!(attr(&tag, name), None, "{name}: {tag}");
    }
}

/// A shape with no active bevel and `RotationType` 0 gets no attribute and no secondary colour, whatever other effect cells it holds.
#[test]
fn a_shape_with_no_bevel_and_no_turn_writes_no_extrusion() {
    let (mut s, _) = rectangle();
    edit_first(&mut s, |sheet| {
        put(sheet, "BevelTopType", 0);
        put(sheet, "BevelBottomType", 0);
        put(sheet, "RotationType", 0);
        put(sheet, "BevelDepthSize", 0.25);
        put(sheet, "BevelDepthColor", "#808080");
        put(sheet, "RotationZAngle", 1.0);
    });
    let want = effects(&s);
    let dir = Dir::new();
    let path = save_as(&mut s, &dir, "flat.odg");
    let content = content(&path);
    assert!(!content.contains("draw:extrusion") && !content.contains(" dr3d:") && !content.contains("secondary-fill-color"), "{content}");
    assert!(!content.contains("fp-c-Bevel") && !content.contains("fp-c-Rotation"), "{content}");
    assert_eq!(effects(&reopened(&path)), want);
}

/// A one-dimensional line is not a custom shape: no extrusion, and its cells ride in DiaCraft's data.
#[test]
fn a_line_gets_no_extrusion_and_keeps_its_cells() {
    let line = r#"<draw:line draw:style-name="gr1" draw:layer="layout" draw:name="Line" svg:x1="2cm" svg:y1="2cm" svg:x2="8cm" svg:y2="5cm"/>"#;
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "line.odg", &Drawing::new().page(line).bytes());
    edit_first(&mut s, |sheet| {
        put(sheet, "RotationType", 1);
        put(sheet, "BevelTopType", 1);
    });
    let want = effects(&s);
    // Into the opened file.
    let saved = run(&mut s, "file.save", json!({}));
    crate::odg_file::assert_clean(&saved, "the line");
    let path = dir.path("line.odg");
    let in_place = content(&path);
    assert!(!in_place.contains("draw:extrusion") && !in_place.contains("secondary-fill-color"), "{in_place}");
    assert_eq!(effects(&reopened(&path)), want);
    // As a new file.
    let copy = save_as(&mut s, &dir, "copy.odg");
    let new = content(&copy);
    assert!(new.contains("<draw:line") && !new.contains("draw:extrusion") && !new.contains("secondary-fill-color"), "{new}");
    assert_eq!(effects(&reopened(&copy)), want);
}

/// **The off edit**: an edit that leaves no active bevel and `RotationType` 0 writes `draw:extrusion` false and keeps the other attributes.
#[test]
fn turning_the_bevel_and_the_turn_off_writes_the_extrusion_false_and_keeps_the_rest() {
    let mut s = v14();
    let dir = Dir::new();
    let path = save_as(&mut s, &dir, "off.odg");
    let before = geometry(&content(&path));
    let mut open = reopened(&path);
    edit_first(&mut open, |sheet| {
        put(sheet, "BevelTopType", 0);
        put(sheet, "RotationType", 0);
    });
    let want = effects(&open);
    let saved = run(&mut open, "file.save", json!({}));
    crate::odg_file::assert_clean(&saved, "the off edit");
    let after = geometry(&content(&path));
    let mut expected = extrusion(&before);
    expected[0] = "draw:extrusion=false".to_owned();
    assert_eq!(extrusion(&after), expected, "{after}");
    assert!(!content(&path).contains("fp-c-RotationType="), "nothing is judged against an extrusion that is off");
    assert_eq!(effects(&reopened(&path)), want);
}

/// The drawing at `path` taken through a `.diacraft` file: it keeps what it holds of the `.odg` and has no package to write into, so that its next `.odg` is the model writer's.
#[track_caller]
pub(crate) fn through_diacraft(path: &str, dir: &Dir) -> Session {
    let mut open = reopened(path);
    let native = dir.path("through.diacraft");
    run(&mut open, "file.save_as", json!({ "path": native }));
    reopened(&native)
}

/// **The model writer writes the geometry element the file held**: as it was while no effect changed, again or off when one did, and what no cell takes stays.
#[test]
fn a_drawing_through_a_diacraft_file_keeps_the_extrusion_or_writes_it_again() {
    let mut s = v14();
    let dir = Dir::new();
    let path = save_as(&mut s, &dir, "first.odg");

    let mut same = through_diacraft(&path, &dir);
    let want = effects(&same);
    let copy = save_as(&mut same, &dir, "same.odg");
    let copied = content(&copy);
    assert_eq!(extrusion(&geometry(&copied)), V14, "{copied}");
    assert!(shape_style(&copied).contains("draw:secondary-fill-color=\"#808080\""), "{copied}");
    assert!(copied.contains("fp-c-RotationXAngle="), "{copied}");
    assert_eq!(effects(&reopened(&copy)), want);

    let mut turned = through_diacraft(&path, &dir);
    edit_first(&mut turned, |sheet| {
        put(sheet, "RotationYAngle", 20f64.to_radians());
        put(sheet, "BevelDepthColor", "#102030");
    });
    let want = effects(&turned);
    let copy = save_as(&mut turned, &dir, "turned.odg");
    let copied = content(&copy);
    assert_eq!(attr(&geometry(&copied), "draw:extrusion-rotation-angle"), Some("20 30"), "{copied}");
    assert!(shape_style(&copied).contains("draw:secondary-fill-color=\"#102030\""), "{copied}");
    assert_eq!(effects(&reopened(&copy)), want);

    let mut off = through_diacraft(&path, &dir);
    edit_first(&mut off, |sheet| {
        put(sheet, "BevelTopType", 0);
        put(sheet, "RotationType", 0);
    });
    let want = effects(&off);
    let copy = save_as(&mut off, &dir, "off.odg");
    let mut expected: Vec<String> = V14.iter().map(|s| (*s).to_owned()).collect();
    expected[0] = "draw:extrusion=false".to_owned();
    assert_eq!(extrusion(&geometry(&content(&copy))), expected);
    assert_eq!(effects(&reopened(&copy)), want);
}

/// Another program's extrusion through a `.diacraft` file: kept as it was, and its own attributes kept beside what a cell then says.
#[test]
fn another_programs_extrusion_through_a_diacraft_file_keeps_what_no_cell_says() {
    let dir = Dir::new();
    let held = concat!(
        r##"<draw:custom-shape draw:style-name="gr1" draw:text-style-name="P1" draw:layer="layout" draw:name="Solid" svg:width="4cm" svg:height="3cm" svg:x="2cm" svg:y="2cm"><text:p/>"##,
        r##"<draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="non-primitive" draw:extrusion="true" draw:extrusion-depth="1cm 0.5" draw:extrusion-origin="0.25 -0.25" "##,
        r##"draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z N"/></draw:custom-shape>"##,
    );
    drop(open_bytes_in(&dir, "lo.odg", &Drawing::new().page(held).bytes()));
    let path = dir.path("lo.odg");

    let mut same = through_diacraft(&path, &dir);
    let copy = dir.path("same.odg");
    run(&mut same, "file.save_as", json!({ "path": copy }));
    let tag = geometry(&content(&copy));
    for want in ["draw:extrusion=\"true\"", "draw:extrusion-depth=\"1cm 0.5\"", "draw:extrusion-origin=\"0.25 -0.25\""] {
        assert!(tag.contains(want), "{want}: {tag}");
    }
    assert!(!tag.contains("dr3d:") && !tag.contains("draw:extrusion-skew"), "nothing is added: {tag}");

    // (The read gave the shape the turn of ODF's default skew, the top right corner: another corner is a change.)
    let mut turned = through_diacraft(&path, &dir);
    edit_first(&mut turned, |sheet| put(sheet, "RotationType", 3));
    let copy = dir.path("turned.odg");
    run(&mut turned, "file.save_as", json!({ "path": copy }));
    let tag = geometry(&content(&copy));
    for (name, want) in [
        ("draw:extrusion-skew", "50 135"),
        ("dr3d:projection", "parallel"),
        ("draw:extrusion-depth", "1cm 0.5"),
        ("draw:extrusion-origin", "0.25 -0.25"),
    ] {
        assert_eq!(attr(&tag, name), Some(want), "{name}: {tag}");
    }
    assert!(tag.contains("xmlns:dr3d=") || content(&copy).contains("xmlns:dr3d="), "the namespace is declared: {tag}");
}

/// A save with a change of something else leaves the geometry as it was; a change of an effect writes the extrusion and the colour again.
#[test]
fn a_save_into_the_opened_file_writes_the_extrusion_again_only_when_an_effect_changed() {
    let mut s = v14();
    let dir = Dir::new();
    let path = save_as(&mut s, &dir, "edit.odg");
    let before = geometry(&content(&path));

    let mut open = reopened(&path);
    edit_first(&mut open, |sheet| put(sheet, "FillForegnd", "#336699"));
    let saved = run(&mut open, "file.save", json!({}));
    crate::odg_file::assert_clean(&saved, "a fill");
    let content_after = content(&path);
    assert_eq!(geometry(&content_after), before, "the extrusion stays as it was");
    assert!(shape_style(&content_after).contains("draw:secondary-fill-color=\"#808080\""));
    assert!(content_after.contains("fp-c-RotationXAngle="), "the fingerprints stay");

    let mut open = reopened(&path);
    edit_first(&mut open, |sheet| {
        put(sheet, "BevelDepthSize", 24.0 / 72.0);
        put(sheet, "BevelDepthColor", "#102030");
        put(sheet, "RotationYAngle", 20f64.to_radians());
    });
    let want = effects(&open);
    let saved = run(&mut open, "file.save", json!({}));
    crate::odg_file::assert_clean(&saved, "an effect edit");
    let content_after = content(&path);
    let tag = geometry(&content_after);
    assert_eq!(attr(&tag, "draw:extrusion-depth"), Some("30pt 0"), "{tag}");
    assert_eq!(attr(&tag, "draw:extrusion-rotation-angle"), Some("20 30"), "{tag}");
    assert_eq!(attr(&tag, "draw:enhanced-path"), attr(&before, "draw:enhanced-path"), "the outline is untouched");
    assert!(shape_style(&content_after).contains("draw:secondary-fill-color=\"#102030\""), "{content_after}");
    assert_eq!(effects(&reopened(&path)), want);

    // A change to a perspective: a viewpoint comes, the skew goes.
    let mut open = reopened(&path);
    edit_first(&mut open, |sheet| {
        put(sheet, "RotationType", 2);
        put(sheet, "Perspective", 60f64.to_radians());
    });
    let saved = run(&mut open, "file.save", json!({}));
    crate::odg_file::assert_clean(&saved, "a perspective");
    let tag = geometry(&content(&path));
    assert_eq!(attr(&tag, "dr3d:projection"), Some("perspective"), "{tag}");
    assert_eq!(attr(&tag, "draw:extrusion-viewpoint"), Some("(0in 0in 1.732051in)"), "{tag}");
    assert_eq!(attr(&tag, "draw:extrusion-skew"), None, "{tag}");

    // A resize of a perspective moves the viewpoint (its distance goes with the larger side).
    let mut open = reopened(&path);
    let id = open.document().unwrap().pages.iter().find(|p| !p.background).unwrap().shapes.iter().next().unwrap().id;
    run(&mut open, "shape.size", json!({"ids": [id], "width": 4.0}));
    let saved = run(&mut open, "file.save", json!({}));
    assert_checked(&saved);
    let tag = geometry(&content(&path));
    assert_eq!(attr(&tag, "draw:extrusion-viewpoint"), Some("(0in 0in 3.464102in)"), "{tag}");
}

/// A plain rectangle of a file that a flip writes again as a custom shape takes the extrusion its cells make.
#[test]
fn a_plain_rectangle_written_again_as_a_custom_shape_takes_the_extrusion() {
    let rect = r#"<draw:rect draw:style-name="gr1" draw:layer="layout" draw:name="Plain" svg:width="4cm" svg:height="3cm" svg:x="2cm" svg:y="2cm"/>"#;
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "rect.odg", &Drawing::new().page(rect).bytes());
    edit_first(&mut s, |sheet| {
        put(sheet, "BevelTopType", 1);
        put(sheet, "BevelTopHeight", 6.0 / 72.0);
        put(sheet, "BevelDepthColor", "#808080");
    });
    let id = s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().shapes.iter().next().unwrap().id;
    run(&mut s, "shape.flip", json!({"ids": [id], "axis": "horizontal"}));
    let want = effects(&s);
    let saved = run(&mut s, "file.save", json!({}));
    assert_checked(&saved);
    let content = content(&dir.path("rect.odg"));
    let tag = geometry(&content);
    assert_eq!(attr(&tag, "draw:extrusion"), Some("true"), "{tag}");
    assert_eq!(attr(&tag, "draw:extrusion-depth"), Some("6pt 0"), "{tag}");
    assert!(shape_style(&content).contains("draw:secondary-fill-color=\"#808080\""), "{content}");
    assert_eq!(effects(&reopened(&dir.path("rect.odg"))), want);
}

/// A turn with no depth, then a bevel's height given in a later session: the depth follows, though `BevelDepthSize` was never set.
#[test]
fn a_bevel_height_given_to_a_turned_shape_deepens_it() {
    let (mut s, _) = rectangle();
    edit_first(&mut s, |sheet| put(sheet, "RotationType", 1));
    let dir = Dir::new();
    let path = save_as(&mut s, &dir, "deepen.odg");
    assert_eq!(attr(&geometry(&content(&path)), "draw:extrusion-depth"), Some("0pt 0"));
    for as_copy in [true, false] {
        let mut open = reopened(&path);
        edit_first(&mut open, |sheet| {
            put(sheet, "BevelTopType", 1);
            put(sheet, "BevelTopHeight", 6.0 / 72.0);
        });
        let written = if as_copy {
            save_as(&mut open, &dir, "deepen-copy.odg")
        } else {
            let saved = run(&mut open, "file.save", json!({}));
            crate::odg_file::assert_clean(&saved, "a height");
            path.clone()
        };
        assert_eq!(attr(&geometry(&content(&written)), "draw:extrusion-depth"), Some("6pt 0"), "as a copy {as_copy}");
    }
}

/// A bevel given to a shape of an opened file that had none writes the extrusion and the colour in place.
#[test]
fn a_bevel_given_to_a_shape_of_an_opened_file_writes_an_extrusion() {
    let (mut s, _) = rectangle();
    let dir = Dir::new();
    let path = save_as(&mut s, &dir, "plain.odg");
    let mut open = reopened(&path);
    edit_first(&mut open, |sheet| {
        put(sheet, "BevelTopType", 1);
        put(sheet, "BevelTopHeight", 6.0 / 72.0);
        put(sheet, "BevelDepthColor", "#808080");
    });
    let want = effects(&open);
    let saved = run(&mut open, "file.save", json!({}));
    crate::odg_file::assert_clean(&saved, "a new bevel");
    let content = content(&path);
    let tag = geometry(&content);
    assert_eq!(attr(&tag, "draw:extrusion"), Some("true"), "{tag}");
    assert_eq!(attr(&tag, "draw:extrusion-depth"), Some("6pt 0"), "{tag}");
    assert_eq!(attr(&tag, "draw:extrusion-color"), Some("true"), "{tag}");
    assert!(shape_style(&content).contains("draw:secondary-fill-color=\"#808080\""), "{content}");
    assert!(content.contains("fp-c-BevelTopType="), "{content}");
    assert_eq!(effects(&reopened(&path)), want);
}

/// A Save As of an opened drawing (the model writer, which writes the geometry the file held) keeps the extrusion while no effect changed, and writes it again, or off, when one did.
#[test]
fn a_save_as_of_an_opened_drawing_keeps_the_extrusion_or_writes_it_again() {
    let mut s = v14();
    let dir = Dir::new();
    let path = save_as(&mut s, &dir, "first.odg");

    let mut open = reopened(&path);
    let want = effects(&open);
    let copy = save_as(&mut open, &dir, "copy.odg");
    let copied = content(&copy);
    assert_eq!(extrusion(&geometry(&copied)), V14, "{copied}");
    assert!(shape_style(&copied).contains("draw:secondary-fill-color=\"#808080\""), "{copied}");
    assert!(copied.contains("fp-c-RotationXAngle="), "{copied}");
    assert_eq!(effects(&reopened(&copy)), want);

    let mut open = reopened(&path);
    edit_first(&mut open, |sheet| {
        put(sheet, "RotationYAngle", 20f64.to_radians());
        put(sheet, "BevelDepthColor", "#102030");
    });
    let want = effects(&open);
    let turned = save_as(&mut open, &dir, "turned.odg");
    let content_turned = content(&turned);
    assert_eq!(attr(&geometry(&content_turned), "draw:extrusion-rotation-angle"), Some("20 30"), "{content_turned}");
    assert!(shape_style(&content_turned).contains("draw:secondary-fill-color=\"#102030\""), "{content_turned}");
    assert_eq!(effects(&reopened(&turned)), want);

    let mut open = reopened(&path);
    edit_first(&mut open, |sheet| {
        put(sheet, "BevelTopType", 0);
        put(sheet, "RotationType", 0);
    });
    let want = effects(&open);
    let off = save_as(&mut open, &dir, "off.odg");
    let mut expected: Vec<String> = V14.iter().map(|s| (*s).to_owned()).collect();
    expected[0] = "draw:extrusion=false".to_owned();
    assert_eq!(extrusion(&geometry(&content(&off))), expected);
    assert_eq!(effects(&reopened(&off)), want);
}

/// A custom shape of another program that has an extrusion: kept as held while no effect cell changed, written again from the cells once one did, with the attributes no cell takes kept.
#[test]
fn an_extrusion_of_the_file_is_kept_until_an_effect_changes() {
    let held = concat!(
        r##"<draw:custom-shape draw:style-name="gr1" draw:text-style-name="P1" draw:layer="layout" draw:name="Solid" svg:width="4cm" svg:height="3cm" svg:x="2cm" svg:y="2cm"><text:p/>"##,
        r##"<draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="non-primitive" draw:extrusion="true" draw:extrusion-allowed="true" draw:extrusion-depth="1cm 0.5" "##,
        r##"draw:extrusion-origin="0.25 -0.25" draw:extrusion-number-of-line-segments="12" draw:extrusion-first-light-direction="(50 0 10)" draw:extrusion-metal="true" "##,
        r##"dr3d:projection="parallel" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z N"/></draw:custom-shape>"##,
    );
    let kept = ["draw:extrusion-allowed=\"true\"", "draw:extrusion-origin=\"0.25 -0.25\"", "draw:extrusion-number-of-line-segments=\"12\""];
    let theirs = [
        "draw:extrusion=\"true\"",
        "draw:extrusion-depth=\"1cm 0.5\"",
        "draw:extrusion-first-light-direction=\"(50 0 10)\"",
        "draw:extrusion-metal=\"true\"",
    ];
    let dir = Dir::new();
    let bytes = Drawing::new().page(held).bytes();

    // A move, saved into the file and as a copy: every attribute as it was.
    let mut s = open_bytes_in(&dir, "lo.odg", &bytes);
    edit_first(&mut s, |sheet| put(sheet, "PinX", 3.0));
    let saved = run(&mut s, "file.save", json!({}));
    assert_checked(&saved);
    let tag = geometry(&content(&dir.path("lo.odg")));
    for want in kept.iter().chain(&theirs) {
        assert!(tag.contains(want), "{want}: {tag}");
    }
    let copy = save_as(&mut s, &dir, "lo-copy.odg");
    let tag = geometry(&content(&copy));
    for want in kept.iter().chain(&theirs) {
        assert!(tag.contains(want), "{want}: {tag}");
    }

    // A turn and a material given to it: what those cells judge is written from them, in place and as a copy; what no cell of the shape judges stays theirs, and so does what no cell takes.
    for as_copy in [false, true] {
        let mut s = open_bytes_in(&dir, "again.odg", &bytes);
        edit_first(&mut s, |sheet| {
            put(sheet, "RotationType", 1);
            put(sheet, "RotationXAngle", 30f64.to_radians());
            put(sheet, "BevelMaterialType", 3);
        });
        let path = if as_copy {
            save_as(&mut s, &dir, "again-copy.odg")
        } else {
            let saved = run(&mut s, "file.save", json!({}));
            crate::odg_file::assert_clean(&saved, "a turn on another program's extrusion");
            dir.path("again.odg")
        };
        let tag = geometry(&content(&path));
        for (name, want) in [
            ("draw:extrusion", "true"),
            ("draw:extrusion-rotation-angle", "0 30"),
            ("draw:extrusion-skew", "0 45"),
            ("draw:extrusion-metal", "false"),
            ("draw:extrusion-diffusion", "90%"),
            ("draw:extrusion-shininess", "20%"),
            ("draw:extrusion-depth", "1cm 0.5"),
            ("draw:extrusion-first-light-direction", "(50 0 10)"),
        ] {
            assert_eq!(attr(&tag, name), Some(want), "as a copy {as_copy}, {name}: {tag}");
        }
        for want in &kept {
            assert!(tag.contains(want), "as a copy {as_copy}, {want}: {tag}");
        }
    }

    // A bevel's type alone gives no length: their depth stays. The light was read into the shape's cells, so another angle of it turns it, and their material stays.
    let mut s = open_bytes_in(&dir, "type.odg", &bytes);
    edit_first(&mut s, |sheet| {
        put(sheet, "BevelTopType", 1);
        put(sheet, "BevelLightingAngle", 90);
    });
    let saved = run(&mut s, "file.save", json!({}));
    crate::odg_file::assert_clean(&saved, "a bevel type on another program's extrusion");
    let tag = geometry(&content(&dir.path("type.odg")));
    assert_eq!(attr(&tag, "draw:extrusion-depth"), Some("1cm 0.5"), "{tag}");
    assert_eq!(attr(&tag, "draw:extrusion-first-light-direction"), Some("(0.5 -0.5 0.707107)"), "{tag}");
    assert_eq!(attr(&tag, "draw:extrusion-metal"), Some("true"), "{tag}");

    // A depth given to it takes theirs' place.
    let mut s = open_bytes_in(&dir, "deep.odg", &bytes);
    edit_first(&mut s, |sheet| {
        put(sheet, "BevelTopType", 1);
        put(sheet, "BevelDepthSize", 12.0 / 72.0);
    });
    let saved = run(&mut s, "file.save", json!({}));
    crate::odg_file::assert_clean(&saved, "a depth on another program's extrusion");
    let tag = geometry(&content(&dir.path("deep.odg")));
    assert_eq!(attr(&tag, "draw:extrusion-depth"), Some("12pt 0"), "{tag}");
    assert_eq!(attr(&tag, "draw:extrusion-metal"), Some("true"), "{tag}");
}

/// The two kinds of save validate against ODF 1.4's schema when it is at hand (`ODF_SCHEMA_RNG`), in the crate's own tests; here the written values only follow its forms.
#[test]
fn a_hostile_number_in_an_effect_cell_never_writes_an_invalid_value() {
    let (mut s, _) = rectangle();
    edit_first(&mut s, |sheet| {
        put(sheet, "RotationType", 2);
        put(sheet, "Perspective", "1e300");
        put(sheet, "RotationXAngle", "1e300");
        put(sheet, "RotationYAngle", "NaN");
        put(sheet, "BevelTopType", 1);
        put(sheet, "BevelTopHeight", "-1e300");
        put(sheet, "BevelDepthSize", "1e300");
        put(sheet, "BevelDepthColor", "not a colour");
        put(sheet, "BevelLightingType", 99);
        put(sheet, "BevelLightingAngle", "inf");
        put(sheet, "BevelMaterialType", -3);
    });
    let dir = Dir::new();
    let path = dir.path("hostile.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let tag = geometry(&content(&path));
    for value in extrusion(&tag) {
        let value = value.split_once('=').unwrap().1;
        assert!(
            ["true", "false", "parallel", "perspective", "flat", "draft"].contains(&value)
                || !value.contains("NaN") && !value.contains("inf") && !value.contains('e'),
            "{tag}"
        );
        assert!(value.len() < 40, "{tag}");
    }
    assert_eq!(attr(&tag, "draw:extrusion-color"), Some("false"), "{tag}");
    assert!(!content(&path).contains("secondary-fill-color"), "no colour to say");
}

// A bevel a shape takes from its theme, its master or its style sheet.

/// The shape shows its effect cells, and holds none of them.
#[track_caller]
pub(crate) fn assert_holds_none(s: &Session) {
    let held: Vec<String> = effects(s).into_iter().filter(|line| !line.ends_with(": none")).collect();
    assert!(held.is_empty(), "the shape holds effect cells: {held:?}");
}

/// The `ID` of the first shape of the first foreground page.
fn first_id(s: &Session) -> u32 {
    s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().shapes.iter().next().unwrap().id
}

/// The bevel the first shape shows (`shape.formatting`), `Null` for none.
pub(crate) fn bevel_shown(s: &mut Session) -> Json {
    let id = first_id(s);
    run(s, "shape.formatting", json!({"ids": [id]}))["shapes"][0]["bevel"].clone()
}

/// Gives the drawing's current page a theme and the effect scheme `scheme`.
pub(crate) fn theme(s: &mut Session, scheme: &str) {
    run(s, "theme.apply", json!({"theme": "tidepool"}));
    run(s, "theme.effects", json!({ "scheme": scheme }));
}

/// A rectangle on a page whose effect scheme is `scheme`.
pub(crate) fn themed(scheme: &str) -> Session {
    let (mut s, _) = rectangle();
    theme(&mut s, scheme);
    s
}

/// The geometry tag of a rectangle of a new drawing that **holds** what Brookpebble gives a drawn rectangle.
fn brookpebble_held_tag() -> String {
    let (mut s, id) = rectangle();
    run(
        &mut s,
        "shape.bevel",
        json!({"ids": [id], "top": "soft_round", "top_height": 2, "material": "warm_matte", "lighting": "soft", "lighting_angle": 0}),
    );
    let dir = Dir::new();
    let path = save_as(&mut s, &dir, "held.odg");
    geometry(&content(&path))
}

/// Each of the three effect schemes that give a bevel is written as an extrusion of a new drawing, the same one a shape that holds the values writes; the shape holds none of them, before and
/// after the save, and still takes them from its theme when the file is opened.
#[test]
fn a_bevel_a_theme_gives_is_written_as_an_extrusion_and_no_cell_of_the_shape_changes() {
    for (scheme, depth) in [("brookpebble", "2pt 0"), ("pewtermark", "1.5pt 0"), ("dewbead", "4pt 0")] {
        let mut s = themed(scheme);
        assert_holds_none(&s);
        assert_ne!(bevel_shown(&mut s), Json::Null, "{scheme}: the shape shows the theme's bevel");
        let dir = Dir::new();
        let path = save_as(&mut s, &dir, "themed.odg");
        let content = content(&path);
        let tag = geometry(&content);
        assert_eq!(attr(&tag, "draw:extrusion"), Some("true"), "{scheme}: {tag}");
        assert_eq!(attr(&tag, "draw:extrusion-depth"), Some(depth), "{scheme}: {tag}");
        assert!(!content.contains("fp-c-Bevel") && !content.contains("fp-c-Rotation"), "{scheme}: no cell is carried: {content}");
        assert_holds_none(&s);
        let mut open = reopened(&path);
        assert_holds_none(&open);
        assert_ne!(bevel_shown(&mut open), Json::Null, "{scheme}: still the theme's");
        if scheme == "brookpebble" {
            assert_eq!(extrusion(&tag), extrusion(&brookpebble_held_tag()), "{tag}");
        }
    }
}

/// A scheme with no bevel writes none, and a line on a page that has one gets none.
#[test]
fn a_theme_with_no_bevel_writes_no_extrusion_and_a_line_gets_none() {
    let mut s = themed("moonhalo");
    let dir = Dir::new();
    let path = save_as(&mut s, &dir, "plain.odg");
    assert!(!content(&path).contains("draw:extrusion"), "{}", content(&path));

    // A line of a file (one-dimensional, `BeginX` its own) on a page that takes a bevel.
    let line = r#"<draw:line draw:style-name="gr1" draw:layer="layout" draw:name="Line" svg:x1="2cm" svg:y1="2cm" svg:x2="8cm" svg:y2="5cm"/>"#;
    let mut s = open_bytes_in(&dir, "line.odg", &Drawing::new().page(line).bytes());
    theme(&mut s, "brookpebble");
    let saved = run(&mut s, "file.save", json!({}));
    assert_checked(&saved);
    let written = content(&dir.path("line.odg"));
    assert!(written.contains("<draw:line") && !written.contains("draw:extrusion"), "{written}");
}

/// The members of a group on a themed page are written with the theme's bevel.
#[test]
fn the_members_of_a_group_take_the_themes_bevel() {
    let (mut s, first) = rectangle();
    let made = run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[5.0, 3.0], [6.0, 4.0]]}));
    run(&mut s, "shape.group", json!({"ids": [first, crate::edit::id_of(&made)]}));
    theme(&mut s, "dewbead");
    let dir = Dir::new();
    let path = save_as(&mut s, &dir, "group.odg");
    let content = content(&path);
    assert_eq!(content.matches("draw:extrusion=\"true\"").count(), 2, "{content}");
}

/// A bevel the master of an instance holds is written, with its depth colour and its perspective, and the instance gets none of the cells.
#[test]
fn a_masters_bevel_is_written_as_an_extrusion() {
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0}));
    s.edit("test: the master's bevel", |d| {
        let id = d.pages.iter().find(|p| !p.background).unwrap().shapes.iter().next().unwrap().master.unwrap();
        let at = d.masters.iter().position(|m| m.id == id).unwrap();
        let master = Arc::make_mut(d.masters.get_mut(at).unwrap());
        let shape = Arc::make_mut(master.shapes.get_mut(0).unwrap());
        let sheet = Arc::make_mut(&mut shape.sheet);
        put(sheet, "BevelTopType", 1);
        put(sheet, "BevelTopHeight", 6.0 / 72.0);
        put(sheet, "BevelDepthColor", "#808080");
        put(sheet, "RotationType", 2);
        put(sheet, "Perspective", 60f64.to_radians());
        Ok(())
    })
    .unwrap();
    assert_holds_none(&s);
    let dir = Dir::new();
    let path = save_as(&mut s, &dir, "master.odg");
    let content = content(&path);
    let tag = geometry(&content);
    assert_eq!(attr(&tag, "draw:extrusion"), Some("true"), "{tag}");
    assert_eq!(attr(&tag, "draw:extrusion-depth"), Some("6pt 0"), "{tag}");
    assert_eq!(attr(&tag, "dr3d:projection"), Some("perspective"), "{tag}");
    assert!(attr(&tag, "draw:extrusion-viewpoint").is_some(), "{tag}");
    assert_eq!(attr(&tag, "draw:extrusion-color"), Some("true"), "{tag}");
    assert!(shape_style(&content).contains("draw:secondary-fill-color=\"#808080\""), "{content}");
    assert_holds_none(&s);
}

/// A bevel of the style sheet the shape follows is written, and the shape gets none of the cells.
#[test]
fn a_style_sheets_bevel_is_written_as_an_extrusion() {
    let (mut s, _) = rectangle();
    s.edit("test: a style sheet with a bevel", |d| {
        let mut sheet = Sheet { links: diacraft_doc::Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
        put(&mut sheet, "BevelTopType", 1);
        put(&mut sheet, "BevelTopHeight", 6.0 / 72.0);
        d.add_style(Style { id: 40, name: Some(Arc::from("Raised")), name_u: Some(Arc::from("Raised")), sheet: Arc::new(sheet), ..Style::default() })
            .unwrap();
        Ok(())
    })
    .unwrap();
    edit_first(&mut s, |sheet| sheet.links.fill = Some(40));
    assert_holds_none(&s);
    let dir = Dir::new();
    let path = save_as(&mut s, &dir, "style.odg");
    let tag = geometry(&content(&path));
    assert_eq!(attr(&tag, "draw:extrusion"), Some("true"), "{tag}");
    assert_eq!(attr(&tag, "draw:extrusion-depth"), Some("6pt 0"), "{tag}");
    assert_holds_none(&s);
}

/// **A save into the opened file follows the theme**: a change to a scheme with a bevel writes the extrusion, a change back turns it off, and a save with no change writes nothing.
#[test]
fn a_theme_changed_on_a_drawing_read_from_odg_is_written_into_the_file() {
    let (mut s, _) = rectangle();
    let dir = Dir::new();
    let path = save_as(&mut s, &dir, "change.odg");
    assert!(!content(&path).contains("draw:extrusion"));

    let mut open = reopened(&path);
    theme(&mut open, "brookpebble");
    let saved = run(&mut open, "file.save", json!({}));
    crate::odg_file::assert_clean(&saved, "a theme with a bevel");
    let written = content(&path);
    let tag = geometry(&written);
    assert_eq!(attr(&tag, "draw:extrusion"), Some("true"), "{tag}");
    assert_eq!(attr(&tag, "draw:extrusion-depth"), Some("2pt 0"), "{tag}");
    assert!(!written.contains("fp-c-Bevel") && !written.contains("fp-c-Rotation"), "{written}");
    assert_holds_none(&open);

    // A scheme with no bevel in the same session: the extrusion is turned off.
    run(&mut open, "theme.effects", json!({"scheme": "moonhalo"}));
    let saved = run(&mut open, "file.save", json!({}));
    crate::odg_file::assert_clean(&saved, "a theme without a bevel");
    let tag = geometry(&content(&path));
    assert_eq!(attr(&tag, "draw:extrusion"), Some("false"), "{tag}");
    assert_eq!(attr(&tag, "draw:extrusion-depth"), Some("2pt 0"), "the other attributes stay: {tag}");
    assert_holds_none(&open);

    // And another bevel after it writes it again; a save after that, of nothing, changes nothing of it.
    run(&mut open, "theme.effects", json!({"scheme": "dewbead"}));
    let saved = run(&mut open, "file.save", json!({}));
    crate::odg_file::assert_clean(&saved, "a third theme");
    let tag = geometry(&content(&path));
    assert_eq!((attr(&tag, "draw:extrusion"), attr(&tag, "draw:extrusion-depth")), (Some("true"), Some("4pt 0")), "{tag}");

    // The file read again follows its theme still; a save of it with no change is its bytes.
    let bytes = std::fs::read(&path).unwrap();
    let mut again = reopened(&path);
    assert_holds_none(&again);
    assert_ne!(bevel_shown(&mut again), Json::Null);
    let saved = run(&mut again, "file.save", json!({}));
    assert_checked(&saved);
    assert_eq!(std::fs::read(&path).unwrap(), bytes, "nothing changed");

    // A move leaves the extrusion as it was; a theme without a bevel, read from the file as the baseline, turns it off.
    edit_first(&mut again, |sheet| put(sheet, "PinX", 5.0));
    let saved = run(&mut again, "file.save", json!({}));
    assert_checked(&saved);
    assert_eq!(geometry(&content(&path)), tag);
    run(&mut again, "theme.effects", json!({"scheme": "moonhalo"}));
    let saved = run(&mut again, "file.save", json!({}));
    crate::odg_file::assert_clean(&saved, "the theme taken away from a file read again");
    assert_eq!(attr(&geometry(&content(&path)), "draw:extrusion"), Some("false"), "{}", content(&path));
}

/// Another program's extrusion was read into the shape's own cells, so no theme takes its place: with or without a bevel of its own, the theme leaves the file's extrusion as it was.
#[test]
fn another_programs_extrusion_keeps_its_own_cells_whatever_the_theme() {
    let held = concat!(
        r##"<draw:custom-shape draw:style-name="gr1" draw:text-style-name="P1" draw:layer="layout" draw:name="Solid" svg:width="4cm" svg:height="3cm" svg:x="2cm" svg:y="2cm"><text:p/>"##,
        r##"<draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="non-primitive" draw:extrusion="true" draw:extrusion-depth="1cm 0.5" draw:extrusion-origin="0.25 -0.25" "##,
        r##"draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z N"/></draw:custom-shape>"##,
    );
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "theirs.odg", &Drawing::new().page(held).bytes());
    for scheme in ["moonhalo", "brookpebble"] {
        theme(&mut s, scheme);
        let saved = run(&mut s, "file.save", json!({}));
        assert_checked(&saved);
        let tag = geometry(&content(&dir.path("theirs.odg")));
        for want in ["draw:extrusion=\"true\"", "draw:extrusion-depth=\"1cm 0.5\"", "draw:extrusion-origin=\"0.25 -0.25\""] {
            assert!(tag.contains(want), "{scheme}, {want}: {tag}");
        }
    }
}

/// Saves as `name` in `dir` and gives the path. **The check after the save may not name `kept-data`**, which is where an extrusion that was not asked for in the right way would show: a themed shape
/// that went through a `.diacraft` file and is written from the model has one item of its style differ, as it does with no bevel at all (found with the build before this task; not the extrusion's).
#[track_caller]
pub(crate) fn save_as_told(s: &mut Session, dir: &Dir, name: &str) -> String {
    let path = dir.path(name);
    let saved = run(s, "file.save_as", json!({ "path": path }));
    for class in saved["checked"]["classes"].as_array().into_iter().flatten() {
        assert_ne!(class["class"], "kept-data", "the check names the kept markup: {saved}");
    }
    path
}

/// **The model writer** (a drawing that came through a `.diacraft` file): the element the file held is kept while the theme is the same, written again when it gives another bevel, and
/// turned off when it gives none.
#[test]
fn a_theme_changed_through_a_diacraft_file_is_in_the_element_the_file_held() {
    let mut s = themed("brookpebble");
    let dir = Dir::new();
    let path = save_as(&mut s, &dir, "first.odg");
    let first = geometry(&content(&path));

    let mut same = through_diacraft(&path, &dir);
    let copy = save_as_told(&mut same, &dir, "same.odg");
    assert_eq!(extrusion(&geometry(&content(&copy))), extrusion(&first), "{}", content(&copy));
    assert_holds_none(&same);

    let mut other = through_diacraft(&path, &dir);
    run(&mut other, "theme.effects", json!({"scheme": "dewbead"}));
    let copy = save_as_told(&mut other, &dir, "other.odg");
    assert_eq!(attr(&geometry(&content(&copy)), "draw:extrusion-depth"), Some("4pt 0"), "{}", content(&copy));

    // A scheme with no bevel has another corner radius, so the geometry element is made again from the cells and holds no extrusion; it is never one that says it is on.
    let mut none = through_diacraft(&path, &dir);
    run(&mut none, "theme.effects", json!({"scheme": "moonhalo"}));
    let copy = save_as_told(&mut none, &dir, "none.odg");
    assert!(matches!(attr(&geometry(&content(&copy)), "draw:extrusion"), None | Some("false")), "{}", content(&copy));
}

/// **A deleted-member marker beside an inherited bevel**: master 2 is a group of members 6, 7 and 8, member 6 a square with a bevel of
/// its own; instance 10 keeps member 11 for member 6 and deletes 7 and 8. Member 11 holds no bevel and takes member 6's: the `.odg` writes its extrusion, gives no element to a marker and keeps
/// both markers in the instance's entry of DiaCraft's data; the file read again has the markers, member 11 still holds no bevel, and a save into it with no edit is no edit.
#[test]
fn a_bevel_a_member_takes_from_its_master_is_written_beside_the_markers_of_its_instance() {
    use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder};
    let square = concat!(
        r#"<Section N="Geometry" IX="0"><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="1"/><Cell N="Y" V="0"/></Row>"#,
        r#"<Row T="LineTo" IX="3"><Cell N="X" V="1"/><Cell N="Y" V="1"/></Row><Row T="LineTo" IX="4"><Cell N="X" V="0"/><Cell N="Y" V="1"/></Row>"#,
        r#"<Row T="LineTo" IX="5"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row></Section>"#,
    );
    let member = |id: u32, extra: &str| {
        format!(
            r#"<Shape ID="{id}" Type="Shape"><Cell N="PinX" V="0.5"/><Cell N="PinY" V="0.5"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/>{extra}{square}</Shape>"#
        )
    };
    let master = format!(
        r#"<Shape ID="5" Type="Group"><Cell N="PinX" V="1"/><Cell N="PinY" V="1"/><Cell N="Width" V="2"/><Cell N="Height" V="2"/><Shapes>{}{}{}</Shapes></Shape>"#,
        member(6, r#"<Cell N="BevelTopType" V="1"/><Cell N="BevelTopHeight" V="0.083333333333"/>"#),
        member(7, ""),
        member(8, "")
    );
    let instance = concat!(
        r#"<Shape ID="10" Type="Group" Master="2"><Cell N="PinX" V="3"/><Cell N="PinY" V="3"/><Shapes><Shape ID="11" MasterShape="6"><Cell N="PinX" V="0.5"/></Shape>"#,
        r#"<Shape ID="4294967295" MasterShape="7" Del="1"/><Shape ID="4294967295" MasterShape="8" Del="1"/></Shapes></Shape>"#,
    );
    let page = PageSpec::new(1, "P").sheet(r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#).shapes(instance);
    let dir = Dir::new();
    let vsdx = dir.path("marked.vsdx");
    std::fs::write(&vsdx, VsdxBuilder::new().master(MasterSpec::new(2, "M").shapes(&master)).page(page).build()).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": vsdx }));

    // The members of instance 10: (ID, whether a marker, whether it holds a bevel type of its own).
    let members = |s: &Session| -> Vec<(u32, bool, bool)> {
        let d = s.document().unwrap();
        let group = d.pages.iter().find(|p| !p.background).unwrap().shapes.iter().find(|g| g.id == 10).unwrap().clone();
        group.children.iter().map(|m| (m.id, m.del, m.sheet.cell("BevelTopType").is_some())).collect()
    };
    let want = [(11, false, false), (u32::MAX, true, false), (u32::MAX, true, false)];
    assert_eq!(members(&s), want, "as opened");

    let path = dir.path("marked.odg");
    let saved = run(&mut s, "file.save_as", json!({ "path": path }));
    let classes: Vec<&str> = saved["checked"]["classes"].as_array().unwrap().iter().filter_map(|c| c["class"].as_str()).collect();
    assert!(classes.iter().all(|c| *c == "geometry"), "only the group's frame, as for the markers alone: {saved}");
    let content = content(&path);
    assert!(!content.contains("4294967295"), "no element stands for a marker: {content}");
    let tag = geometry(&content);
    assert_eq!((attr(&tag, "draw:extrusion"), attr(&tag, "draw:extrusion-depth")), (Some("true"), Some("6pt 0")), "{tag}");
    let limits = diacraft_odg::Limits::default();
    let package = diacraft_odg::package::Package::read(&std::fs::read(&path).unwrap(), &limits).unwrap();
    let docfile = package.part("DiaCraft/document.xml").map(|b| String::from_utf8(b.to_vec()).unwrap()).unwrap_or_default();
    assert_eq!(docfile.matches("<diacraft:marker at=\"1\">").count(), 2, "both markers ride in the instance's entry: {docfile}");
    assert_eq!(members(&s), want, "the save put no cell into the member");

    let bytes = std::fs::read(&path).unwrap();
    let mut back = reopened(&path);
    assert_eq!(members(&back), want, "read again");
    run(&mut back, "file.save", json!({}));
    assert_eq!(std::fs::read(&path).unwrap(), bytes, "a save with no edit is no edit");
}
