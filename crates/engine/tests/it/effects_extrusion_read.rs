//! **Reading an extrusion of an `.odg` back** into the effect cells, which side wins after another program edits it, and the record of an extrusion made from
//! inherited values (the owner's rulings (b), Q-ODGEXTRUDE (a) and
//! (a)).

use std::sync::Arc;

use diacraft_doc::Style;
use diacraft_engine::Session;
use serde_json::json;

use crate::alt_text_files::reopened;
use crate::conn_points_files::with_content;
use crate::effects_extrusion::{
    assert_holds_none, attr, bevel_shown, content, edit_first, effects, geometry, put, save_as, save_as_told, theme, themed, through_diacraft, v14,
};
use crate::odg_build::{Dir, Drawing, open_bytes_in, read_back};
use crate::run;

/// The name of the record of an extrusion made from inherited values.
const RECORD: &str = "diacraft:inherited-extrusion";

/// The number the first shape of the drawing holds in the cell `name`, `None` for no cell.
fn held(s: &Session, name: &str) -> Option<f64> {
    let d = s.document().unwrap();
    let shape = d.pages.iter().find(|p| !p.background).unwrap().shapes.iter().next().unwrap();
    shape.sheet.cell(name)?.value.as_ref()?.number()
}

/// The text the first shape of the drawing holds in the cell `name`, in lower case.
fn held_text(s: &Session, name: &str) -> Option<String> {
    let d = s.document().unwrap();
    let shape = d.pages.iter().find(|p| !p.background).unwrap().shapes.iter().next().unwrap();
    Some(shape.sheet.cell(name)?.value.as_ref()?.text().to_ascii_lowercase())
}

/// The names of the effect cells the first shape holds.
fn held_names(s: &Session) -> Vec<String> {
    effects(s).into_iter().filter(|line| !line.ends_with(": none")).map(|line| line.split(':').next().unwrap_or_default().to_owned()).collect()
}

#[track_caller]
fn assert_near(s: &Session, name: &str, want: f64) {
    let got = held(s, name);
    assert!(got.is_some_and(|got| (got - want).abs() < 1e-6), "{name}: {got:?}, expected {want}; held: {:?}", effects(s));
}

/// How many stale items a read of the file at `path` reports.
fn stale(path: &str) -> u64 {
    let (_, report) = read_back(&std::fs::read(path).unwrap());
    report.warning_counts.get("diacraft_stale").copied().unwrap_or(0)
}

/// The file at `path` with `from` in its `content.xml` made `to`, written as `name` in `dir`.
#[track_caller]
fn edited_by_hand(path: &str, dir: &Dir, name: &str, from: &str, to: &str) -> String {
    let was = content(path);
    assert!(was.contains(from), "{from} is not in {was}");
    dir.write(name, &with_content(&std::fs::read(path).unwrap(), &was.replacen(from, to, 1)))
}

/// A custom shape of another program, 4 cm by 3 cm, with `extrusion` as the attributes of its geometry.
fn theirs(extrusion: &str) -> String {
    format!(
        concat!(
            r##"<draw:custom-shape draw:style-name="gr1" draw:text-style-name="P1" draw:layer="layout" draw:name="Solid" svg:width="4cm" svg:height="3cm" svg:x="2cm" svg:y="2cm"><text:p/>"##,
            r##"<draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="non-primitive" {} draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z N"/></draw:custom-shape>"##,
        ),
        extrusion
    )
}

/// An extrusion of another program that says only that it is on reads as ODF's defaults, and a save with no change writes the file's attributes back.
#[test]
fn another_programs_extrusion_is_read_into_the_effect_cells_by_odfs_defaults() {
    let dir = Dir::new();
    let bytes = Drawing::new().page(&theirs(r#"draw:extrusion="true" draw:extrusion-origin="0.25 -0.25""#)).bytes();
    let mut s = open_bytes_in(&dir, "lo.odg", &bytes);
    assert_near(&s, "RotationType", 4.0);
    assert_near(&s, "RotationXAngle", 0.0);
    assert_near(&s, "RotationYAngle", 0.0);
    assert_near(&s, "Perspective", 0.0);
    assert_near(&s, "BevelDepthSize", 0.5);
    assert_near(&s, "BevelTopType", 0.0);
    assert_near(&s, "BevelBottomType", 0.0);
    assert_near(&s, "BevelMaterialType", 1.0);
    assert_near(&s, "BevelLightingType", 1.0);
    // The extrusion has no colour of its own: the sides take the fill's.
    assert_eq!(held_text(&s, "BevelDepthColor").as_deref(), Some("#3465a4"));

    run(&mut s, "file.save", json!({}));
    assert_eq!(std::fs::read(dir.path("lo.odg")).unwrap(), bytes, "a save with no change is the file's bytes");

    // Through a `.diacraft` file, too, the element is as it was.
    let mut through = through_diacraft(&dir.path("lo.odg"), &dir);
    let copy = dir.path("copy.odg");
    run(&mut through, "file.save_as", json!({ "path": copy }));
    let tag = geometry(&content(&copy));
    assert_eq!(attr(&tag, "draw:extrusion"), Some("true"), "{tag}");
    assert_eq!(attr(&tag, "draw:extrusion-origin"), Some("0.25 -0.25"), "{tag}");
    assert!(attr(&tag, "draw:extrusion-depth").is_none() && attr(&tag, "draw:extrusion-skew").is_none(), "nothing is added: {tag}");
    assert_eq!(effects(&reopened(&copy)), effects(&through));
}

/// The mapping, attribute by attribute: the perspective and its viewpoint, the angles, the depth, the material by the first rule that holds, the light's direction.
#[test]
fn another_programs_extrusion_attributes_each_give_their_cell() {
    let dir = Dir::new();
    let open = |extrusion: &str| open_bytes_in(&dir, "lo.odg", &Drawing::new().page(&theirs(extrusion)).bytes());

    // A perspective: 4 cm the larger side, the viewpoint 10 cm away, so 2 atan(4 / 20).
    let s = open(
        r#"draw:extrusion="true" dr3d:projection="perspective" draw:extrusion-viewpoint="(1cm -1cm 10cm)" draw:extrusion-rotation-angle="10 30" draw:extrusion-depth="1in 0.5""#,
    );
    assert_near(&s, "RotationType", 2.0);
    assert_near(&s, "Perspective", 2.0 * (0.2f64).atan());
    assert_near(&s, "RotationYAngle", 10f64.to_radians());
    assert_near(&s, "RotationXAngle", 30f64.to_radians());
    assert_near(&s, "BevelDepthSize", 1.0);

    // A parallel view: no skew is a plain turn, a skew is the corner nearest its angle.
    assert_near(&open(r#"draw:extrusion="true" draw:extrusion-skew="0 45""#), "RotationType", 1.0);
    assert_near(&open(r#"draw:extrusion="true" draw:extrusion-skew="50 130""#), "RotationType", 3.0);
    assert_near(&open(r#"draw:extrusion="true" draw:extrusion-skew="50 -135""#), "RotationType", 5.0);
    assert_near(&open(r#"draw:extrusion="true" draw:extrusion-skew="50 300""#), "RotationType", 6.0);

    // The material: draft, metal, an unlit face, a shine, matte.
    for (extrusion, want) in [
        (r#"dr3d:shade-mode="draft" draw:extrusion-metal="true""#, 8.0),
        (r#"draw:extrusion-metal="true" draw:extrusion-light-face="false""#, 4.0),
        (r#"draw:extrusion-light-face="false" draw:extrusion-specularity="50%""#, 7.0),
        (r#"draw:extrusion-specularity="50%""#, 3.0),
        (r#"draw:extrusion-specularity="0%""#, 1.0),
    ] {
        assert_near(&open(&format!(r#"draw:extrusion="true" {extrusion}"#)), "BevelMaterialType", want);
    }

    // No light at all is Flat's rig; a first light from straight above is 45 degrees clockwise of Three Point's key.
    let s = open(r#"draw:extrusion="true" draw:extrusion-first-light-level="0%" draw:extrusion-second-light-level="0%""#);
    assert_near(&s, "BevelLightingType", 12.0);
    let s = open(r#"draw:extrusion="true" draw:extrusion-first-light-direction="(0 -1 1)""#);
    assert_near(&s, "BevelLightingAngle", 45.0);

    // An extrusion that is off, and one that is not there, give no cell.
    assert_holds_none(&open(r#"draw:extrusion="false" draw:extrusion-depth="1cm 0""#));
}

/// The sides' colour is the style's secondary fill colour while the extrusion says it uses it.
#[test]
fn the_sides_colour_is_the_styles_secondary_colour_when_the_extrusion_uses_it() {
    let dir = Dir::new();
    let mut drawing = Drawing::new();
    drawing.auto.push_str(
        r##"<style:style style:name="gr9" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#3465a4" draw:secondary-fill-color="#808080"/></style:style>"##,
    );
    let page = theirs(r#"draw:extrusion="true" draw:extrusion-color="true""#).replace(r#"draw:style-name="gr1""#, r#"draw:style-name="gr9""#);
    let s = open_bytes_in(&dir, "lo.odg", &drawing.page(&page).bytes());
    assert_eq!(held_text(&s, "BevelDepthColor").as_deref(), Some("#808080"));
}

/// DiaCraft's own file changed by hand. The turn is read from the file as one, with one warning, and what ODF cannot hold stays.
#[test]
fn a_turn_changed_in_another_program_is_read_whole_and_the_rest_stays() {
    let mut s = v14();
    let dir = Dir::new();
    let path = save_as(&mut s, &dir, "v14.odg");
    let want = effects(&s);

    // The file unchanged: no warning, every cell as saved.
    assert_eq!(stale(&path), 0);
    assert_eq!(effects(&reopened(&path)), want);

    let turned = edited_by_hand(&path, &dir, "turned.odg", r#"draw:extrusion-rotation-angle="10 30""#, r#"draw:extrusion-rotation-angle="20 30""#);
    assert_eq!(stale(&turned), 1, "one stale item");
    let open = reopened(&turned);
    assert_near(&open, "RotationYAngle", 20f64.to_radians());
    assert_near(&open, "RotationXAngle", 30f64.to_radians());
    assert_near(&open, "RotationType", 1.0);
    assert_near(&open, "BevelTopType", 1.0);
    assert_near(&open, "BevelTopHeight", 6.0 / 72.0);
    assert_near(&open, "BevelDepthSize", 12.0 / 72.0);
    assert_near(&open, "BevelContourSize", 2.0 / 72.0);
    assert_near(&open, "BevelMaterialType", 4.0);
}

/// The second case: LibreOffice removed the solid.
#[test]
fn an_extrusion_turned_off_in_another_program_clears_the_turn_the_bevels_and_the_depth() {
    let mut s = v14();
    let dir = Dir::new();
    let path = save_as(&mut s, &dir, "v14.odg");
    let off = edited_by_hand(&path, &dir, "off.odg", r#"draw:extrusion="true""#, r#"draw:extrusion="false""#);
    assert_eq!(stale(&off), 1);
    let open = reopened(&off);
    for name in ["RotationType", "BevelTopType", "BevelBottomType", "BevelDepthSize"] {
        assert_near(&open, name, 0.0);
    }
    assert_near(&open, "BevelContourSize", 2.0 / 72.0);
    assert_near(&open, "RotationXAngle", 30f64.to_radians());
    assert_near(&open, "BevelTopHeight", 6.0 / 72.0);
}

/// The depth: the new thickness less the bevel heights DiaCraft still holds, not below 0. The light and the material are read alone.
#[test]
fn a_depth_a_light_or_a_material_changed_in_another_program_is_read_alone() {
    let mut s = v14();
    let dir = Dir::new();
    let path = save_as(&mut s, &dir, "v14.odg");

    let deep = edited_by_hand(&path, &dir, "deep.odg", r#"draw:extrusion-depth="18pt 0""#, r#"draw:extrusion-depth="36pt 0""#);
    assert_eq!(stale(&deep), 1);
    let open = reopened(&deep);
    assert_near(&open, "BevelDepthSize", 30.0 / 72.0);
    assert_near(&open, "BevelTopType", 1.0);
    assert_near(&open, "BevelTopHeight", 6.0 / 72.0);
    assert_near(&open, "RotationYAngle", 10f64.to_radians());

    let shallow = edited_by_hand(&path, &dir, "shallow.odg", r#"draw:extrusion-depth="18pt 0""#, r#"draw:extrusion-depth="2pt 0""#);
    assert_near(&reopened(&shallow), "BevelDepthSize", 0.0);

    let matte = edited_by_hand(&path, &dir, "matte.odg", r#"draw:extrusion-metal="true""#, r#"draw:extrusion-metal="false""#);
    assert_eq!(stale(&matte), 1);
    let open = reopened(&matte);
    assert_near(&open, "BevelMaterialType", 3.0);
    assert_near(&open, "BevelDepthSize", 12.0 / 72.0);

    let colour = edited_by_hand(&path, &dir, "colour.odg", r##"draw:secondary-fill-color="#808080""##, r##"draw:secondary-fill-color="#102030""##);
    assert_eq!(held_text(&reopened(&colour), "BevelDepthColor").as_deref(), Some("#102030"));
}

/// Another program that writes the same length in its own unit changed nothing.
#[test]
fn a_length_written_in_another_unit_is_not_a_change() {
    let mut s = v14();
    let dir = Dir::new();
    let path = save_as(&mut s, &dir, "v14.odg");
    let same = edited_by_hand(&path, &dir, "cm.odg", r#"draw:extrusion-depth="18pt 0""#, r#"draw:extrusion-depth="0.635cm 0""#);
    assert_eq!(stale(&same), 0);
    assert_eq!(effects(&reopened(&same)), effects(&s));
}

/// An extrusion made from the theme's bevel carries a record, and the reopened shape still takes its bevel from the theme.
#[test]
fn an_extrusion_from_a_theme_carries_a_record_and_the_shape_keeps_following_the_theme() {
    let mut s = themed("brookpebble");
    let dir = Dir::new();
    let path = save_as(&mut s, &dir, "themed.odg");
    assert!(content(&path).contains(RECORD), "{}", content(&path));
    assert_eq!(stale(&path), 0);

    let bytes = std::fs::read(&path).unwrap();
    let mut open = reopened(&path);
    assert_holds_none(&open);
    assert_ne!(bevel_shown(&mut open), serde_json::Value::Null, "the theme's bevel");
    run(&mut open, "file.save", json!({}));
    assert_eq!(std::fs::read(&path).unwrap(), bytes, "a save with no change");

    run(&mut open, "theme.effects", json!({"scheme": "dewbead"}));
    run(&mut open, "file.save", json!({}));
    let tag = geometry(&content(&path));
    assert_eq!(attr(&tag, "draw:extrusion-depth"), Some("4pt 0"), "{tag}");
    assert!(content(&path).contains(RECORD), "the record follows the extrusion");
    assert_eq!(stale(&path), 0);
    let mut again = reopened(&path);
    assert_holds_none(&again);
    assert_ne!(bevel_shown(&mut again), serde_json::Value::Null);

    // A scheme with no bevel turns the extrusion off, and the record goes.
    run(&mut again, "theme.effects", json!({"scheme": "moonhalo"}));
    run(&mut again, "file.save", json!({}));
    assert_eq!(attr(&geometry(&content(&path)), "draw:extrusion"), Some("false"));
    assert!(!content(&path).contains(RECORD), "{}", content(&path));
    assert_holds_none(&reopened(&path));
}

/// A theme given to a drawing that was opened from a file with none: the record is written into the file with the extrusion, and the next open still follows the theme.
#[test]
fn a_theme_given_to_an_opened_file_is_recorded_in_it() {
    let (mut s, dir) = (blank_rectangle(), Dir::new());
    let path = save_as(&mut s, &dir, "plain.odg");
    let mut open = reopened(&path);
    theme(&mut open, "brookpebble");
    run(&mut open, "file.save", json!({}));
    assert!(content(&path).contains(RECORD), "{}", content(&path));
    assert_holds_none(&reopened(&path));
}

fn blank_rectangle() -> Session {
    let mut s = crate::blank_session();
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[2.0, 3.0], [4.0, 4.0]]}));
    s
}

/// A shape that takes its bevel from the theme and holds one cell of its own: the record covers the rest, so the reopened shape holds that cell and no other.
#[test]
fn a_shape_with_one_cell_of_its_own_over_a_theme_bevel_reopens_holding_that_cell_alone() {
    let mut s = themed("brookpebble");
    edit_first(&mut s, |sheet| put(sheet, "BevelDepthSize", 12.0 / 72.0));
    let dir = Dir::new();
    let path = save_as(&mut s, &dir, "one.odg");
    assert_eq!(stale(&path), 0);
    assert_eq!(held_names(&reopened(&path)), ["BevelDepthSize"]);
}

/// Another program changed what DiaCraft wrote from the theme. Only the part it changed goes into the shape.
#[test]
fn a_part_of_a_themes_extrusion_changed_in_another_program_goes_into_the_shape_alone() {
    let mut s = themed("brookpebble");
    let dir = Dir::new();
    let path = save_as(&mut s, &dir, "themed.odg");

    let turned = edited_by_hand(&path, &dir, "turned.odg", r#"draw:extrusion-rotation-angle="0 0""#, r#"draw:extrusion-rotation-angle="20 30""#);
    assert_eq!(stale(&turned), 1);
    let mut open = reopened(&turned);
    assert_eq!(held_names(&open), ["RotationType", "RotationXAngle", "RotationYAngle", "Perspective"]);
    assert_near(&open, "RotationType", 1.0);
    assert_near(&open, "RotationYAngle", 20f64.to_radians());
    assert_near(&open, "RotationXAngle", 30f64.to_radians());
    assert_near(&open, "Perspective", 0.0);
    assert_ne!(bevel_shown(&mut open), serde_json::Value::Null, "the bevel is still the theme's");

    // The next save of the shape carries its own cells, and the next open reads them with no warning.
    edit_first(&mut open, |sheet| put(sheet, "PinX", 5.0));
    run(&mut open, "file.save", json!({}));
    assert_eq!(stale(&turned), 0);
    assert_eq!(effects(&reopened(&turned)), effects(&open));

    let deep = edited_by_hand(&path, &dir, "deep.odg", r#"draw:extrusion-depth="2pt 0""#, r#"draw:extrusion-depth="10pt 0""#);
    assert_eq!(stale(&deep), 1);
    let open = reopened(&deep);
    assert_eq!(held_names(&open), ["BevelDepthSize"]);
    assert_near(&open, "BevelDepthSize", 8.0 / 72.0);

    let off = edited_by_hand(&path, &dir, "off.odg", r#"draw:extrusion="true""#, r#"draw:extrusion="false""#);
    assert_eq!(stale(&off), 1);
    let open = reopened(&off);
    assert_eq!(held_names(&open), ["BevelTopType", "BevelBottomType", "BevelDepthSize", "RotationType"]);
    for name in ["RotationType", "BevelTopType", "BevelBottomType", "BevelDepthSize"] {
        assert_near(&open, name, 0.0);
    }
}

/// A custom shape of another program with no extrusion, which then takes a bevel from a style sheet: written as an `.odg`, with the record.
fn styled_odg(dir: &Dir) -> String {
    let bytes = Drawing::new().page(&theirs("")).bytes();
    let mut s = open_bytes_in(dir, "styled.odg", &bytes);
    s.edit("test: a style sheet with a bevel", |d| {
        let mut sheet =
            diacraft_doc::Sheet { links: diacraft_doc::Links { line: Some(0), fill: Some(0), text: Some(0) }, ..diacraft_doc::Sheet::default() };
        put(&mut sheet, "BevelTopType", 1);
        put(&mut sheet, "BevelTopHeight", 6.0 / 72.0);
        d.add_style(Style { id: 40, name: Some(Arc::from("Raised")), name_u: Some(Arc::from("Raised")), sheet: Arc::new(sheet), ..Style::default() })
            .unwrap();
        Ok(())
    })
    .unwrap();
    edit_first(&mut s, |sheet| sheet.links = diacraft_doc::Links { line: Some(40), fill: Some(40), text: Some(40) });
    let native = dir.path("with-bevel.diacraft");
    run(&mut s, "file.save_as", json!({ "path": native }));
    save_as_told(&mut reopened(&native), dir, "with-bevel.odg")
}

/// A bevel from a style sheet, written to `.odg`, then the style taken away before the last save of a `.diacraft` file: the next `.odg` has no extrusion left.
#[test]
fn a_style_taken_away_before_the_last_diacraft_save_leaves_no_extrusion_behind() {
    let dir = Dir::new();
    let path = styled_odg(&dir);
    let tag = geometry(&content(&path));
    assert_eq!((attr(&tag, "draw:extrusion"), attr(&tag, "draw:extrusion-depth")), (Some("true"), Some("6pt 0")), "{tag}");
    assert!(content(&path).contains(RECORD), "{}", content(&path));
    assert_holds_none(&reopened(&path));

    // The style stays: through a `.diacraft` file the extrusion and its record are as they were.
    let mut same = through_diacraft(&path, &dir);
    let copy = save_as_told(&mut same, &dir, "same.odg");
    assert_eq!(attr(&geometry(&content(&copy)), "draw:extrusion"), Some("true"), "{}", content(&copy));
    assert!(content(&copy).contains(RECORD), "{}", content(&copy));
    assert_holds_none(&reopened(&copy));

    let mut open = reopened(&path);
    edit_first(&mut open, |sheet| sheet.links = diacraft_doc::Links { line: Some(0), fill: Some(0), text: Some(0) });
    let native = dir.path("taken.diacraft");
    run(&mut open, "file.save_as", json!({ "path": native }));
    let mut later = reopened(&native);
    let copy = save_as_told(&mut later, &dir, "later.odg");
    let written = content(&copy);
    assert!(matches!(attr(&geometry(&written), "draw:extrusion"), None | Some("false")), "{written}");
    assert!(!written.contains(RECORD), "{written}");
    let mut back = reopened(&copy);
    assert_holds_none(&back);
    assert_eq!(bevel_shown(&mut back), serde_json::Value::Null);
}
