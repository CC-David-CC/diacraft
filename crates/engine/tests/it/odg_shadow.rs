//! **An `.odg` says the shadow a shape shows, wherever it comes from** (its own cells, its master, a style sheet or the page's default), DiaCraft reopens its own file with the
//! shadow it had, and a shadow edited in another program wins on reopening.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Links, Master, Shape, ShapeList, Sheet, Style, Value};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::alt_text_files::{ids, reopened};
use crate::conn_points_files::with_content;
use crate::edit::{doc, drop_shape};
use crate::hyperlinks::edit_shape;
use crate::odg_build::{Dir, Drawing, content_of, rect_on};
use crate::{blank_session, run};

/// The id the test master takes, and the id of the test style sheet.
const MASTER: u32 = 7;
const STYLE: u32 = 9;

/// The cells an `.odg`'s shadow markup stands for.
const CELLS: [&str; 6] = ["ShdwPattern", "ShapeShdwType", "ShdwForegnd", "ShdwForegndTrans", "ShapeShdwOffsetX", "ShapeShdwOffsetY"];

fn put(sheet: &mut Sheet, cells: &[(&str, &str)]) {
    for (name, value) in cells {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
    }
}

/// A shadow in another colour, 40 percent through, 0.2 in right and 0.1 in down, of the type `kind`.
fn whole_shadow(kind: &'static str) -> [(&'static str, &'static str); 6] {
    [
        ("ShdwPattern", "1"),
        ("ShapeShdwType", kind),
        ("ShdwForegnd", "#102030"),
        ("ShdwForegndTrans", "0.4"),
        ("ShapeShdwOffsetX", "0.2"),
        ("ShapeShdwOffsetY", "-0.1"),
    ]
}

/// A drawing with one rectangle that stands for a master which holds `master`, with `own` on the rectangle itself.
fn of_master(master: &[(&str, &str)], own: &[(&str, &str)]) -> Session {
    let mut s = blank_session();
    let mut master_shape = Shape::new(1);
    put(Arc::make_mut(&mut master_shape.sheet), master);
    s.edit("test: a master", |d| {
        d.add_master(Master { id: MASTER, shapes: ShapeList::from_vec(vec![Arc::new(master_shape)]), ..Master::default() }).unwrap();
        Ok(())
    })
    .unwrap();
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    edit_shape(&mut s, id, |shape| {
        shape.master = Some(MASTER);
        shape.master_shape = Some(1);
        put(Arc::make_mut(&mut shape.sheet), own);
    });
    s
}

/// A drawing with one rectangle whose fill style sheet holds `style`, with `own` on the rectangle itself.
fn of_style(style: &[(&str, &str)], own: &[(&str, &str)]) -> Session {
    let mut s = blank_session();
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    put(&mut sheet, style);
    s.edit("test: a style sheet", |d| {
        d.add_style(Style {
            id: STYLE,
            name: Some(Arc::from("Shadow sheet")),
            name_u: Some(Arc::from("Shadow sheet")),
            sheet: Arc::new(sheet),
            ..Style::default()
        })
        .unwrap();
        Ok(())
    })
    .unwrap();
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    edit_shape(&mut s, id, |shape| {
        let sheet = Arc::make_mut(&mut shape.sheet);
        sheet.links.fill = Some(STYLE);
        put(sheet, own);
    });
    s
}

/// A drawing with one rectangle that holds `own`, on a page that holds `page`.
fn on_page(page: &[(&str, &str)], own: &[(&str, &str)]) -> Session {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    edit_shape(&mut s, id, |shape| put(Arc::make_mut(&mut shape.sheet), own));
    s.edit("test: the page's shadow", |d| {
        let first = Arc::make_mut(d.pages.get_mut(0).unwrap());
        put(Arc::make_mut(&mut first.sheet), page);
        Ok(())
    })
    .unwrap();
    s
}

/// The drawing saved as an `.odg` in `dir`, and the path.
fn saved(s: &mut Session, dir: &Dir, name: &str) -> String {
    let path = dir.path(name);
    run(s, "file.save_as", json!({ "path": path }));
    path
}

/// The start tag of the graphic properties of the style the drawing's only shape names, or an empty string when the style has none.
fn graphics(path: &str) -> String {
    let content = content_of(&std::fs::read(path).unwrap());
    let body = &content[content.find("<office:body").expect("a body")..];
    let at = body.find("draw:style-name=\"").expect("a styled shape") + "draw:style-name=\"".len();
    let name = &body[at..at + body[at..].find('"').expect("a quote")];
    let style = content.find(&format!("style:name=\"{name}\"")).expect("the style");
    let rest = &content[style..];
    let rest = &rest[..rest.find("</style:style>").unwrap_or(rest.len())];
    match rest.find("<style:graphic-properties") {
        Some(from) => start_tag(&rest[from..]).to_owned(),
        None => String::new(),
    }
}

/// The start tag `text` begins with: up to the first `>` that is in no attribute's value.
fn start_tag(text: &str) -> &str {
    let mut quoted = false;
    let end = text.char_indices().find(|(_, c)| {
        quoted ^= *c == '"';
        *c == '>' && !quoted
    });
    &text[..end.expect("a tag's end").0]
}

/// The value of the attribute `name` of the start tag `tag`.
fn attr(tag: &str, name: &str) -> Option<String> {
    let at = tag.find(&format!(" {name}=\""))? + name.len() + 3;
    Some(tag[at..at + tag[at..].find('"')?].to_owned())
}

/// What the five shadow attributes say.
fn said(path: &str) -> [Option<String>; 5] {
    let tag = graphics(path);
    ["draw:shadow", "draw:shadow-color", "draw:shadow-opacity", "draw:shadow-offset-x", "draw:shadow-offset-y"].map(|name| attr(&tag, name))
}

/// The length an attribute of the file holds, in inches.
fn inches(text: &str) -> f64 {
    let cut = text.find(|c: char| c.is_ascii_alphabetic()).expect("a unit");
    let number: f64 = text[..cut].parse().expect("a number");
    match &text[cut..] {
        "in" => number,
        "cm" => number / 2.54,
        "mm" => number / 25.4,
        "pt" => number / 72.0,
        other => panic!("unit {other}"),
    }
}

/// The file says `draw:shadow` `shown`, the colour, the opacity and the offsets in inches (the file's y runs down).
#[track_caller]
fn assert_said(path: &str, shown: &str, colour: &str, opacity: &str, x: f64, y: f64) {
    let [shadow, shadow_colour, shadow_opacity, offset_x, offset_y] = said(path);
    assert_eq!(shadow.as_deref(), Some(shown), "draw:shadow in {}", graphics(path));
    assert_eq!(shadow_colour.map(|c| c.to_ascii_lowercase()).as_deref(), Some(colour), "draw:shadow-color");
    assert_eq!(shadow_opacity.as_deref(), Some(opacity), "draw:shadow-opacity");
    let (offset_x, offset_y) = (offset_x.expect("an offset x"), offset_y.expect("an offset y"));
    assert!((inches(&offset_x) - x).abs() < 1e-3, "offset x {offset_x}, wanted {x} in");
    assert!((inches(&offset_y) - y).abs() < 1e-3, "offset y {offset_y}, wanted {y} in");
}

/// The shadow the drawing's only shape shows, as `shape.formatting` tells it.
fn shown(s: &mut Session) -> Json {
    let id = ids(s)[0];
    run(s, "shape.formatting", json!({ "ids": [id] }))["shapes"][0]["shadow"].clone()
}

/// The shadow cells the drawing's only shape holds itself, by name, each `None` when it holds none.
fn own(s: &Session) -> Vec<(&'static str, Option<String>)> {
    let page = doc(s).pages.iter().find(|p| !p.background).unwrap();
    let shape = page.shapes.iter().next().unwrap();
    CELLS.iter().map(|name| (*name, shape.sheet.cells.get(*name).and_then(|c| c.value.as_ref()).map(|v| v.text().to_string()))).collect()
}

fn number_of(s: &Session, name: &str) -> Option<f64> {
    own(s).into_iter().find(|(n, _)| *n == name).and_then(|(_, v)| v).and_then(|v| v.parse().ok())
}

/// The file at `path` opened, with the warnings the open gave, one of which would say that DiaCraft's data was left out.
fn opened_quietly(path: &str) -> Session {
    let mut s = Session::isolated();
    let answer = run(&mut s, "file.open", json!({ "path": path }));
    let warnings = answer["warnings"].to_string();
    assert!(!warnings.contains("left out"), "the open left out data: {warnings}");
    s
}

/// The colour of the shadow the drawing's only shape shows, in lower case.
fn colour_shown(s: &mut Session) -> String {
    shown(s)["color"].as_str().expect("a shadow").to_ascii_lowercase()
}

/// DiaCraft's data holds an item for the shadow's colour and for no other cell of the shadow.
#[track_caller]
fn assert_data_of_the_colour_only(tag: &str) {
    for name in CELLS {
        assert_eq!(tag.contains(&format!("fp-c-{name}=")), name == "ShdwForegnd", "data about {name}: {tag}");
    }
}

/// A shadow in a file DiaCraft wrote, changed as another program would: each `from` in `content.xml` becomes `to`.
fn changed_elsewhere(path: &str, edits: &[(&str, &str)]) {
    let bytes = std::fs::read(path).unwrap();
    let mut content = content_of(&bytes);
    for (from, to) in edits {
        assert!(content.contains(from), "{from} is not in the file: {content}");
        content = content.replace(from, to);
    }
    std::fs::write(path, with_content(&bytes, &content)).unwrap();
}

/// Saved, reopened and asserted: the file's shadow markup, the shadow shown as before, and the own cells as before.
#[track_caller]
fn round_trip(s: &mut Session, name: &str, markup: (&str, &str, &str, f64, f64)) -> (Dir, String, Session) {
    let (want_shown, want_own) = (shown(s), own(s));
    let dir = Dir::new();
    let path = saved(s, &dir, name);
    let (visible, colour, opacity, x, y) = markup;
    assert_said(&path, visible, colour, opacity, x, y);
    let mut back = opened_quietly(&path);
    assert_eq!(shown(&mut back), want_shown, "the shadow shown after reopening");
    assert_eq!(own(&back), want_own, "the shape's own cells after reopening");
    (dir, path, back)
}

// ---- the three cases of an inner shadow the shape does not hold whole --------------------------------------------------------------------

/// **Case A**: the shape holds the pattern and its master gives the inner type.
#[test]
fn case_a_an_inner_type_from_the_master_is_written_hidden_and_comes_back() {
    let mut s = of_master(&whole_shadow("3"), &[("ShdwPattern", "1")]);
    assert_eq!(shown(&mut s)["kind"], json!(3), "the shape shows an inner shadow");
    let (_dir, _path, back) = round_trip(&mut s, "a.odg", ("hidden", "#102030", "60%", 0.2, 0.1));
    assert_eq!(number_of(&back, "ShapeShdwType"), None, "the type stays the master's");
}

/// **Case B**: the shape says "use the page's shadow type" and the page's type is inner.
#[test]
fn case_b_an_inner_type_from_the_page_default_is_written_hidden_and_comes_back() {
    let mut s = on_page(
        &[("ShdwType", "3"), ("ShdwOffsetX", "0.15"), ("ShdwOffsetY", "-0.15")],
        &[("ShdwPattern", "1"), ("ShapeShdwType", "0"), ("ShdwForegnd", "#102030"), ("ShdwForegndTrans", "0.4")],
    );
    assert_eq!(shown(&mut s)["kind"], json!(3), "the shape shows an inner shadow");
    let (_dir, _path, back) = round_trip(&mut s, "b.odg", ("hidden", "#102030", "60%", 0.15, 0.15));
    assert_eq!(number_of(&back, "ShapeShdwType"), Some(0.0));
}

/// **Case C**: the shape holds the pattern and a style sheet gives the inner type. The save keeps the type: DiaCraft reopens its own file with an inner shadow.
#[test]
fn case_c_an_inner_type_from_a_style_sheet_is_written_hidden_and_is_not_lost() {
    let mut s = of_style(&whole_shadow("3"), &[("ShdwPattern", "1")]);
    let before = shown(&mut s);
    assert_eq!(before["kind"], json!(3), "the shape shows an inner shadow");
    let dir = Dir::new();
    let path = saved(&mut s, &dir, "c.odg");
    assert_said(&path, "hidden", "#102030", "60%", 0.2, 0.1);
    let mut back = opened_quietly(&path);
    assert_eq!(shown(&mut back), before, "the inner type, the colour and the offsets come back");
    assert_eq!(number_of(&back, "ShapeShdwType"), Some(3.0), "the style sheet's type is the shape's now");
}

// ---- a shadow that only the master gives ------------------------------------------------------------------------------------------------

/// A shadow that only the master gives is written, outer and inner, and the shape goes on following its master.
#[test]
fn a_shadow_that_only_the_master_gives_is_written_and_still_follows_the_master() {
    for (kind, visible) in [("1", "visible"), ("3", "hidden")] {
        let mut s = of_master(&whole_shadow(kind), &[]);
        assert_eq!(shown(&mut s)["kind"], json!(kind.parse::<u8>().unwrap()));
        let (_dir, _path, back) = round_trip(&mut s, "m.odg", (visible, "#102030", "60%", 0.2, 0.1));
        assert!(own(&back).iter().all(|(_, v)| v.is_none()), "{kind}: no cell of its own: {:?}", own(&back));
    }
}

/// Offsets of a shadow whose type is the page's default are the page's, whatever the shape holds.
#[test]
fn the_offsets_of_a_page_default_shadow_are_the_pages() {
    let mut s = on_page(
        &[("ShdwType", "1"), ("ShdwOffsetX", "0.125"), ("ShdwOffsetY", "-0.25")],
        &[
            ("ShdwPattern", "1"),
            ("ShapeShdwType", "0"),
            ("ShdwForegnd", "#102030"),
            ("ShdwForegndTrans", "0.4"),
            ("ShapeShdwOffsetX", "0.5"),
            ("ShapeShdwOffsetY", "-0.5"),
        ],
    );
    let (_dir, _path, back) = round_trip(&mut s, "p.odg", ("visible", "#102030", "60%", 0.125, 0.25));
    assert_eq!(number_of(&back, "ShapeShdwOffsetX"), Some(0.5), "the shape's own offset is kept");
}

// ---- a shape with its own shadow cells ---------------------------------------------------------------------------------------------------

/// **A shape that holds its whole shadow writes as before**: the attributes of its cells. The command gives the colour as a formula, which DiaCraft's data keeps; a colour another program gives
/// still wins.
#[test]
fn a_shadow_the_shape_holds_whole_is_written_from_its_cells() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    run(
        &mut s,
        "shape.shadow",
        json!({"ids": [id], "on": true, "color": "#204060", "transparency": 40, "blur": 6, "distance": 4, "angle": 45, "size": 100}),
    );
    let want = shown(&mut s);
    let dir = Dir::new();
    let path = saved(&mut s, &dir, "own.odg");
    let tag = graphics(&path);
    assert_said(&path, "visible", "#204060", "60%", 4.0 * 45f64.to_radians().cos() / 72.0, 4.0 * 45f64.to_radians().sin() / 72.0);
    assert!(attr(&tag, "loext:shadow-blur").is_some(), "{tag}");
    assert_data_of_the_colour_only(&tag);
    assert_eq!(shown(&mut opened_quietly(&path)), want);
    changed_elsewhere(&path, &[("draw:shadow-color=\"#204060\"", "draw:shadow-color=\"#aa0000\"")]);
    assert_eq!(colour_shown(&mut reopened(&path)), "#aa0000");
}

// ---- a drawing another program wrote -------------------------------------------------------------------------------------------------

/// A drawing of another program in `dir`: the default style gives every shadow a colour and offsets, and its one shape's style only says that the shadow is shown.
fn another_programs(dir: &Dir) -> String {
    let mut drawing = Drawing::new().common(
        r##"<style:default-style style:family="graphic"><style:graphic-properties draw:shadow-color="#808080" draw:shadow-offset-x="0.3cm" draw:shadow-offset-y="0.3cm"/></style:default-style>"##,
    );
    drawing.auto.push_str(
        r##"<style:style style:name="gr3" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#3465a4" draw:shadow="visible"/></style:style>"##,
    );
    let drawing = drawing.page(&rect_on("gr3", "Box", (2.0, 2.0, 4.0, 3.0), ""));
    let path = dir.path("theirs.odg");
    std::fs::write(&path, drawing.bytes()).unwrap();
    path
}

/// **A shadow another program wrote, and nobody edited, is written as it was**: no attribute of the default style is copied onto the shape's, and DiaCraft adds no data about it.
#[test]
fn a_shadow_another_program_wrote_is_written_as_it_was() {
    let dir = Dir::new();
    let mut open = reopened(&another_programs(&dir));
    let want = shown(&mut open);
    // Through DiaCraft's own format, so that the `.odg` is written from the drawing alone and not spliced into the file it came from.
    let kept = saved(&mut open, &dir, "kept.diacraft");
    let copy = saved(&mut reopened(&kept), &dir, "copy.odg");
    assert_eq!(said(&copy), [Some("visible".to_owned()), None, None, None, None], "{}", graphics(&copy));
    assert!(!graphics(&copy).contains("fp-c-Sh"), "{}", graphics(&copy));
    assert_eq!(shown(&mut reopened(&copy)), want);
}

/// A colour set on it in place is added to the shape's style, and only the colour's formula to DiaCraft's data; a colour the other program gives afterwards wins.
#[test]
fn a_colour_set_on_another_programs_shadow_is_written_and_a_change_there_still_wins() {
    let dir = Dir::new();
    let path = another_programs(&dir);
    let mut open = reopened(&path);
    let id = ids(&open)[0];
    run(&mut open, "shape.shadow", json!({"ids": [id], "color": "#aa0000"}));
    let want = shown(&mut open);
    crate::odg_file::save_loose(&mut open);
    assert_eq!(said(&path), [Some("visible".to_owned()), Some("#aa0000".to_owned()), None, None, None], "{}", graphics(&path));
    assert_data_of_the_colour_only(&graphics(&path));
    assert_eq!(shown(&mut opened_quietly(&path)), want);
    changed_elsewhere(&path, &[("draw:shadow-color=\"#aa0000\"", "draw:shadow-color=\"#00aa00\"")]);
    assert_eq!(colour_shown(&mut reopened(&path)), "#00aa00");
}

// ---- a shadow edited in another program wins ----------------------------------------------------------------------------------------------

/// **An inner shadow that another program turns on is an outer shadow**: the file's hidden shadow had DiaCraft's data of an inner one, and the file's markup wins.
#[test]
fn a_hidden_inner_shadow_turned_on_elsewhere_is_an_outer_shadow() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    run(&mut s, "shape.shadow", json!({"ids": [id], "on": true, "distance": 4, "angle": 45}));
    edit_shape(&mut s, id, |shape| put(Arc::make_mut(&mut shape.sheet), &[("ShapeShdwType", "3")]));
    let dir = Dir::new();
    let path = saved(&mut s, &dir, "inner.odg");
    changed_elsewhere(&path, &[("draw:shadow=\"hidden\"", "draw:shadow=\"visible\"")]);
    let mut back = reopened(&path);
    assert_eq!(number_of(&back, "ShdwPattern"), Some(1.0));
    assert_eq!(shown(&mut back)["kind"], json!(1), "the other program's outer shadow");
}

/// The same where the inner type is the master's and the pattern the shape's own.
#[test]
fn a_masters_inner_shadow_turned_on_elsewhere_is_an_outer_shadow() {
    let mut s = of_master(&whole_shadow("3"), &[("ShdwPattern", "1")]);
    let dir = Dir::new();
    let path = saved(&mut s, &dir, "a.odg");
    changed_elsewhere(&path, &[("draw:shadow=\"hidden\"", "draw:shadow=\"visible\"")]);
    assert_eq!(shown(&mut reopened(&path))["kind"], json!(1));
}

/// A shadow only the master gives, changed in another program, wins: its colour, and its being off.
#[test]
fn a_masters_shadow_changed_elsewhere_wins() {
    let mut s = of_master(&whole_shadow("1"), &[]);
    let dir = Dir::new();
    let path = saved(&mut s, &dir, "m.odg");
    changed_elsewhere(&path, &[("draw:shadow-color=\"#102030\"", "draw:shadow-color=\"#aa0000\"")]);
    let mut back = reopened(&path);
    assert_eq!(shown(&mut back)["color"].as_str().map(str::to_ascii_lowercase).as_deref(), Some("#aa0000"));
    assert_eq!(number_of(&back, "ShdwPattern"), None, "what was not changed stays the master's");

    let mut s = of_master(&whole_shadow("1"), &[]);
    let path = saved(&mut s, &dir, "off.odg");
    changed_elsewhere(&path, &[("draw:shadow=\"visible\"", "draw:shadow=\"hidden\"")]);
    assert_eq!(shown(&mut reopened(&path)), Json::Null, "the other program turned the shadow off");
}

/// The offsets of a page-default shadow changed in another program are the shape's: DiaCraft does not put the page's back over them.
#[test]
fn offsets_of_a_page_default_shadow_changed_elsewhere_win() {
    let mut s = on_page(
        &[("ShdwType", "1"), ("ShdwOffsetX", "0.125"), ("ShdwOffsetY", "-0.125")],
        &[("ShdwPattern", "1"), ("ShapeShdwType", "0"), ("ShdwForegnd", "#102030"), ("ShdwForegndTrans", "0.4")],
    );
    let dir = Dir::new();
    let path = saved(&mut s, &dir, "p.odg");
    let [.., x, _] = said(&path);
    let x = x.expect("an offset");
    changed_elsewhere(&path, &[(&format!("draw:shadow-offset-x=\"{x}\""), "draw:shadow-offset-x=\"0.5in\"")]);
    let mut back = reopened(&path);
    let distance = shown(&mut back)["distance"].as_f64().expect("a shadow");
    assert!((distance - 72.0 * 0.5f64.hypot(0.125)).abs() < 0.1, "{distance} pt");
}

/// **A program that only writes the lengths in another unit changed nothing**: DiaCraft's data of the shadow stays.
#[test]
fn offsets_written_in_another_unit_are_the_same_shadow() {
    let mut s = of_master(&whole_shadow("1"), &[]);
    let want = shown(&mut s);
    let dir = Dir::new();
    let path = saved(&mut s, &dir, "units.odg");
    let [.., x, y] = said(&path);
    let (x, y) = (x.expect("an offset x"), y.expect("an offset y"));
    let in_mm = |text: &str| format!("{:.2}mm", inches(text) * 25.4);
    changed_elsewhere(
        &path,
        &[
            (&format!("draw:shadow-offset-x=\"{x}\""), &format!("draw:shadow-offset-x=\"{}\"", in_mm(&x))),
            (&format!("draw:shadow-offset-y=\"{y}\""), &format!("draw:shadow-offset-y=\"{}\"", in_mm(&y))),
        ],
    );
    let mut back = opened_quietly(&path);
    assert_eq!(own(&back).iter().filter(|(_, v)| v.is_some()).count(), 0, "the shape still follows its master: {:?}", own(&back));
    assert_eq!(shown(&mut back), want);
}

// ---- a drawing saved again ------------------------------------------------------------------------------------------------------------

/// A drawing opened from its own `.odg` and saved again, in place and as a new file, keeps the markup and the shadow.
#[test]
fn a_reopened_drawing_saved_again_keeps_the_shadow_and_its_markup() {
    let cases: [(&str, Session); 4] = [
        ("a", of_master(&whole_shadow("3"), &[("ShdwPattern", "1")])),
        ("master", of_master(&whole_shadow("1"), &[])),
        ("master_inner", of_master(&whole_shadow("3"), &[])),
        (
            "page",
            on_page(
                &[("ShdwType", "3"), ("ShdwOffsetX", "0.15"), ("ShdwOffsetY", "-0.15")],
                &[("ShdwPattern", "1"), ("ShapeShdwType", "0"), ("ShdwForegnd", "#102030"), ("ShdwForegndTrans", "0.4")],
            ),
        ),
    ];
    for (name, mut s) in cases {
        let dir = Dir::new();
        let path = saved(&mut s, &dir, &format!("{name}.odg"));
        let (markup, want) = (said(&path), shown(&mut s));
        let mut open = opened_quietly(&path);
        crate::odg_file::save(&mut open);
        assert_eq!(said(&path), markup, "{name}: a save in place");
        assert_eq!(shown(&mut opened_quietly(&path)), want, "{name}: after a save in place");
        let mut open = opened_quietly(&path);
        let copy = saved(&mut open, &dir, &format!("{name}-copy.odg"));
        assert_eq!(said(&copy), markup, "{name}: saved as another file");
        assert_eq!(shown(&mut opened_quietly(&copy)), want, "{name}: after Save As");
    }
}

/// The cells `cells` put on the only shape of an opened drawing, whose first page an `.odg` numbers otherwise than a new drawing does.
fn put_on_opened(s: &mut Session, cells: &[(&str, &str)]) {
    s.edit("test: edit the opened shape", |d| {
        let page = d.pages.iter().position(|p| !p.background).unwrap();
        let page = Arc::make_mut(d.pages.get_mut(page).unwrap());
        let shape = Arc::make_mut(page.shapes.get_mut(0).unwrap());
        put(Arc::make_mut(&mut shape.sheet), cells);
        Ok(())
    })
    .unwrap();
}

// ---- edits in place (a shape the file holds) ------------------------------------------------------------------------------------------

/// A colour set on a shape that follows its master's shadow is written, and the rest still follows the master; the file's own data is not called stale.
#[test]
fn a_colour_set_on_a_masters_shadow_in_place_is_written_and_the_rest_follows_the_master() {
    let mut s = of_master(&whole_shadow("1"), &[]);
    let dir = Dir::new();
    let path = saved(&mut s, &dir, "m.odg");
    let mut open = opened_quietly(&path);
    let id = ids(&open)[0];
    run(&mut open, "shape.shadow", json!({"ids": [id], "color": "#aa0000"}));
    let want = shown(&mut open);
    crate::odg_file::save(&mut open);
    assert_said(&path, "visible", "#aa0000", "60%", 0.2, 0.1);
    let mut back = opened_quietly(&path);
    assert_eq!(shown(&mut back), want);
    assert_eq!(number_of(&back, "ShdwPattern"), None, "{:?}", own(&back));
    assert_eq!(number_of(&back, "ShapeShdwType"), None);
}

/// The pattern set on a shape whose master gives the inner type, in place, is written hidden.
#[test]
fn a_pattern_set_in_place_on_a_masters_inner_shadow_stays_hidden() {
    let mut s = of_master(&whole_shadow("3"), &[]);
    let dir = Dir::new();
    let path = saved(&mut s, &dir, "m.odg");
    let mut open = opened_quietly(&path);
    put_on_opened(&mut open, &[("ShdwPattern", "1")]);
    let want = shown(&mut open);
    crate::odg_file::save(&mut open);
    assert_said(&path, "hidden", "#102030", "60%", 0.2, 0.1);
    assert_eq!(shown(&mut opened_quietly(&path)), want);
}

/// A shadow switched off in place, then on again: off is written hidden, and on is the outer shadow the command makes.
#[test]
fn a_masters_shadow_switched_off_and_on_in_place_is_written_as_it_shows() {
    let mut s = of_master(&whole_shadow("3"), &[]);
    let dir = Dir::new();
    let path = saved(&mut s, &dir, "m.odg");
    for on in [false, true] {
        let mut open = opened_quietly(&path);
        let id = ids(&open)[0];
        run(&mut open, "shape.shadow", json!({"ids": [id], "on": on}));
        let want = shown(&mut open);
        crate::odg_file::save(&mut open);
        let [shadow, ..] = said(&path);
        assert_eq!(shadow.as_deref(), Some(if on { "visible" } else { "hidden" }), "on {on}");
        assert_eq!(shown(&mut opened_quietly(&path)), want, "on {on}");
    }
}

/// The type of an opened shape set to the page's default, where the default is inner, is written hidden with the page's offsets, and a change another program makes later still wins.
#[test]
fn a_type_set_to_the_pages_default_in_place_writes_the_pages_shadow() {
    let mut s = on_page(
        &[("ShdwType", "3"), ("ShdwOffsetX", "0.15"), ("ShdwOffsetY", "-0.15")],
        &[
            ("ShdwPattern", "1"),
            ("ShapeShdwType", "1"),
            ("ShdwForegnd", "#102030"),
            ("ShdwForegndTrans", "0.4"),
            ("ShapeShdwOffsetX", "0.5"),
            ("ShapeShdwOffsetY", "-0.5"),
        ],
    );
    let dir = Dir::new();
    let path = saved(&mut s, &dir, "p.odg");
    assert_said(&path, "visible", "#102030", "60%", 0.5, 0.5);
    let mut open = opened_quietly(&path);
    put_on_opened(&mut open, &[("ShapeShdwType", "0")]);
    let want = shown(&mut open);
    crate::odg_file::save(&mut open);
    assert_said(&path, "hidden", "#102030", "60%", 0.15, 0.15);
    assert_eq!(shown(&mut opened_quietly(&path)), want);
    changed_elsewhere(&path, &[("draw:shadow=\"hidden\"", "draw:shadow=\"visible\"")]);
    assert_eq!(shown(&mut reopened(&path))["kind"], json!(1), "the other program's outer shadow");
}
