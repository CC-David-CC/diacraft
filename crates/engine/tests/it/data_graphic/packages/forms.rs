//! After a change and E: the forms they added to the saved file, through a `.vsdx` save and open.
//! Four cases: an Icon Set's rules as `visDGField` rows and one `visDGCalloutIconNumber` formula; a Color by Value item in the reference's form
//! (`visDGColorItem`: unique values, and ranges with a picked fill and a text colour); a host with `visDGCBVFill`, its `FillForegnd` formula and a text colour on its `Character` rows; the border
//! member of Show border.
//!
//! Each saved file is read by the format's reader alone (`super::plain`), which knows nothing of data graphics, and its rows are compared by name and value with the drawing that was saved, never
//! by the text of a formula; formulas are checked for what they refer to. The file is then opened again, which must give the same list, the same rows and the same colours, and the formulas must
//! still calculate: a change of Shape Data moves the icon and the colour. The reopened drawing is saved once more, which writes it by the splice path, and opened again.

use diacraft_doc::{Cell, Document, FormulaSlot, RowKey, SectionKey, Shape, Sheet};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::{Held, assert_same, facts, layer_names, plain, saved};
use crate::data_graphic::icon_rules::mixed;
use crate::data_graphic::saved_form::{all_row_names, members, named, top};
use crate::data_graphic::{doc, shape, shape_of, user_of, value};
use crate::edit::drop_shape;
use crate::native_common::{Dir, opened};
use crate::{blank_session, check_session, run};

// ---- the drawings -----------------------------------------------------------------------------------------------------------------

/// A rectangle at `x` with the Shape Data Progress (a number), Status and Name (text).
fn host_with_fields(s: &mut Session, x: f64, progress: &str, status: &str) -> u32 {
    let id = drop_shape(s, "rectangle", x, 5.0);
    let fields = json!([
        {"label": "Progress", "name": "Progress", "type": "number", "value": progress},
        {"label": "Status", "name": "Status", "type": "string", "value": status},
        {"label": "Name", "name": "Name", "type": "string", "value": "Ann"}
    ]);
    run(s, "shapedata.define", json!({"id": id, "fields": fields}));
    id
}

fn define_and_give(s: &mut Session, name: &str, settings: Json, host: u32) {
    let mut params = json!({"name": name});
    for (key, setting) in settings.as_object().into_iter().flatten() {
        params[key] = setting.clone();
    }
    run(s, "data_graphic.define", params);
    run(s, "data_graphic.apply", json!({"graphic": name, "ids": [host]}));
}

/// An Icon Set on Progress with five rules, an Icon Set on Status with text operands, and a Text callout, them.
fn signals(s: &mut Session, host: u32) {
    define_and_give(s, "Signals", json!({"items": mixed(false)}), host);
}

/// The same with Show border: the border member stands at the default position.
fn boxed(s: &mut Session, host: u32) {
    define_and_give(s, "Boxed", json!({"show_border": true, "items": mixed(false)}), host);
}

/// Unique values on the text field Status: a picked fill and a picked text colour, a picked fill alone, and a fill in the reference's THEME form.
fn status_item() -> Json {
    json!({"type": "color_by_value", "field": "{Status}", "assignments": [
        {"value": "Off", "fill": "#0a141e", "text_color": "#0070c0"},
        {"value": "On", "fill": "#00b050"},
        {"value": "Away", "fill": "Theme(RGB(191, 159, 64))"}]})
}

/// Ranges on the number field Progress: the first with no fill (it follows the drawing's theme), the second a picked fill and text colour, and one row of the other table.
fn progress_item() -> Json {
    json!({"type": "color_by_value", "field": "{Progress}", "coloring_method": "range",
        "assignments": [{"from": "50", "to": "100"}, {"from": "0", "to": "50", "fill": "#00aa00", "text_color": "#ffffff"}],
        "other_assignments": [{"value": "21", "fill": "#ff0000"}]})
}

/// The cells a Color by Value host writes, as text: `FillForegnd`, `FillBkgnd` and every cell of the `Character` rows, each with its value and its formula.
fn cells_text(shape: &Shape) -> Vec<String> {
    let mut out = Vec::new();
    for name in ["FillForegnd", "FillBkgnd"] {
        let cell = shape.sheet.cell(name);
        out.push(format!("{name} = {:?} / {}", cell.map(text_of), formula_text(cell)));
    }
    if let Some(section) = shape.sheet.section(&SectionKey::new("Character", None)) {
        for row in &section.rows {
            for (name, cell) in row.cells.iter() {
                out.push(format!("Character {:?} {name:?} = {:?} / {}", row.ix, text_of(cell), formula_text(Some(cell))));
            }
        }
    }
    out
}

/// Two hosts of Color by Value, and what the first held before it was given its graphic.
struct Colours {
    s: Session,
    status: u32,
    range: u32,
    before: Vec<String>,
}

fn colours() -> Colours {
    let mut s = blank_session();
    let status = host_with_fields(&mut s, 3.0, "21", "Off");
    let range = host_with_fields(&mut s, 9.0, "21", "On");
    let before = cells_text(&shape(&s, status));
    define_and_give(&mut s, "Statuses", json!({"items": [status_item()]}), status);
    define_and_give(&mut s, "Ranges", json!({"items": [progress_item()]}), range);
    Colours { s, status, range, before }
}

// ---- reading a shape --------------------------------------------------------------------------------------------------------------

fn text_of(cell: &Cell) -> String {
    cell.value.as_ref().map_or_else(String::new, |v| v.text().to_owned())
}

fn formula_text(cell: Option<&Cell>) -> String {
    match cell.map(|c| &c.formula) {
        Some(FormulaSlot::Local(f)) => f.source.to_string(),
        _ => String::new(),
    }
}

/// The formula of the `User` row `row`.
fn row_formula(shape: &Shape, row: &str) -> String {
    let held = shape.sheet.section(&SectionKey::new("User", None)).and_then(|s| s.row(&RowKey::name(row))).and_then(|r| r.cells.get("Value"));
    formula_text(held)
}

/// The formula of `Character` row 0's `Color`.
fn character_formula(shape: &Shape) -> String {
    let held = shape
        .sheet
        .section(&SectionKey::new("Character", None))
        .and_then(|c| c.rows.iter().find(|r| r.ix == Some(0)))
        .and_then(|r| r.cells.get("Color"));
    formula_text(held)
}

fn user_names(shape: &Shape) -> Vec<String> {
    shape
        .sheet
        .section(&SectionKey::new("User", None))
        .map_or_else(Vec::new, |s| s.rows.iter().filter_map(|r| r.name.as_deref().map(str::to_owned)).collect())
}

/// The values of the `visDGField` rows of a member by the number their suffix writes in hexadecimal digits.
fn field_values(shape: &Shape) -> Vec<String> {
    let mut found: Vec<(u32, String)> = user_names(shape)
        .into_iter()
        .filter_map(|n| Some((u32::from_str_radix(n.strip_prefix("visDGField")?, 16).ok()?, user_of(shape, &n).unwrap_or_default())))
        .collect();
    found.sort();
    found.into_iter().map(|(_, v)| v).collect()
}

/// The name of the `visDGField` row of a member that holds `wanted`.
fn field_row_of(shape: &Shape, wanted: &str) -> String {
    let found = user_names(shape).into_iter().find(|n| n.starts_with("visDGField") && user_of(shape, n).as_deref() == Some(wanted));
    found.unwrap_or_else(|| panic!("no visDGField row holds {wanted}: {:?}", user_names(shape)))
}

/// The rows DiaCraft kept a definition's rules and colours in before the reference's form: the definition's name, an item's number and place, a rule, a field or a colour row of its own. The
/// rows `DiaCraftPart`, `DiaCraftHorizontal` and `DiaCraftVertical` of the styles' sub-shapes are not among them.
fn rows_of_the_old_storage(master: &diacraft_doc::Master) -> Vec<String> {
    let old = |n: &str| {
        n.starts_with("DiaCraftDataGraphic")
            || n.starts_with("DiaCraftRule")
            || n.strip_prefix("DiaCraft").is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
    };
    all_row_names(master).into_iter().filter(|n| old(n)).collect()
}

/// The `visDGColorItem` rows of a definition's top group: name and text.
fn colour_texts(d: &Document, name: &str) -> Vec<(String, String)> {
    let group = top(named(d, name));
    user_names(group).into_iter().filter(|n| n.starts_with("visDGColorItem")).map(|n| (n.clone(), user_of(group, &n).unwrap_or_default())).collect()
}

/// The member of the host `host` that is an instance of the master `style`.
fn member<'a>(d: &'a Document, host: u32, style: &str) -> &'a Shape {
    let square = shape_of(d, 1, host).expect("the square");
    let found = square.children.iter().map(|c| &**c).find(|c| c.master.and_then(|id| d.master(id)).and_then(|m| m.name_u.as_deref()) == Some(style));
    found.unwrap_or_else(|| panic!("the host has no member of {style}"))
}

/// The masters of the host's children, in the order of the children.
fn child_masters(d: &Document, host: u32) -> Vec<String> {
    let square = shape_of(d, 1, host).expect("the square");
    square
        .children
        .iter()
        .filter(|c| !c.del)
        .filter_map(|c| c.master.and_then(|id| d.master(id)).and_then(|m| m.name_u.as_deref().map(str::to_owned)))
        .collect()
}

fn character_colour(s: &Session, id: u32) -> String {
    value(s, 1, id, &diacraft_doc::CellAddr::in_row("Character", None, RowKey::Ix(0), "Color"))
        .map_or_else(String::new, |v| v.text().to_ascii_lowercase())
}

fn fill_row(s: &Session, id: u32) -> Option<String> {
    user_of(&shape(s, id), "visDGCBVFill")
}

// ---- the file against the drawing -------------------------------------------------------------------------------------------------

/// The rows of a sheet that belong to a data graphic (`visDG…`, `msv…`): name and value, in the order of their names.
fn data_rows(sheet: &Sheet) -> Vec<(String, String)> {
    let Some(user) = sheet.section(&SectionKey::new("User", None)) else { return Vec::new() };
    let mut rows: Vec<(String, String)> = user
        .rows
        .iter()
        .filter_map(|r| {
            let name = r.name.as_deref().filter(|n| n.starts_with("visDG") || n.starts_with("msv"))?;
            Some((name.to_owned(), r.cells.get("Value").map(text_of).unwrap_or_default()))
        })
        .collect();
    rows.sort();
    rows
}

/// Two numbers are the same number whatever digits write them; other values are the same text.
fn same_value(a: &str, b: &str) -> bool {
    match (a.parse::<f64>(), b.parse::<f64>()) {
        (Ok(x), Ok(y)) => (x - y).abs() < 1e-9,
        _ => a == b,
    }
}

fn same_sheet(what: &str, file: &Sheet, drawing: &Sheet) {
    let (in_file, in_drawing) = (data_rows(file), data_rows(drawing));
    let names = |rows: &[(String, String)]| rows.iter().map(|r| r.0.clone()).collect::<Vec<_>>();
    assert_eq!(names(&in_file), names(&in_drawing), "{what}: the rows of the file and of the drawing");
    for ((name, a), (_, b)) in in_file.iter().zip(&in_drawing) {
        assert!(same_value(a, b), "{what}: {name} is {a:?} in the file and {b:?} in the drawing");
    }
}

/// A definition master as the file holds it and as the drawing has it: its page sheet, its top group and each member.
fn same_master(file: &Document, drawing: &Document, name: &str) {
    let (in_file, in_drawing) = (named(file, name), named(drawing, name));
    same_sheet(&format!("{name}: page sheet"), &in_file.sheet, &in_drawing.sheet);
    same_sheet(&format!("{name}: top group"), &top(in_file).sheet, &top(in_drawing).sheet);
    let (a, b) = (members(in_file), members(in_drawing));
    assert_eq!(a.len(), b.len(), "{name}: the members");
    for (at, (x, y)) in a.iter().zip(&b).enumerate() {
        assert_eq!(x.name_u, y.name_u, "{name}: member {at}");
        same_sheet(&format!("{name}: member {at}"), &x.sheet, &y.sheet);
    }
}

/// A host as the file holds it and as the drawing has it: its own rows and each child's.
fn same_host(file: &Document, drawing: &Document, id: u32) {
    let (in_file, in_drawing) = (shape_of(file, 1, id).expect("the square in the file"), shape_of(drawing, 1, id).expect("the square"));
    same_sheet(&format!("host {id}"), &in_file.sheet, &in_drawing.sheet);
    let live = |host: &Shape| host.children.iter().filter(|c| !c.del).cloned().collect::<Vec<_>>();
    let (a, b) = (live(in_file), live(in_drawing));
    assert_eq!(a.len(), b.len(), "host {id}: its children");
    for (at, (x, y)) in a.iter().zip(&b).enumerate() {
        same_sheet(&format!("host {id}: child {at}"), &x.sheet, &y.sheet);
    }
}

/// Every relationship of the page and of the masters names a part the package holds.
fn every_row_has_its_part(bytes: &[u8]) {
    let package = diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).expect("the file is a package");
    for part in [format!("{}/pages/page1.xml", diacraft_testkit::package::DIR), format!("{}/masters/masters.xml", diacraft_testkit::package::DIR)] {
        let rels = package.rels(&part).expect("relationships");
        for target in rels.items.iter().filter(|r| r.ty.ends_with("/master")).filter_map(|r| r.target.clone()) {
            assert!(package.part(&target).is_some(), "{part} names {target}, which the package holds");
        }
    }
}

/// The list, the facts of the squares and what they hold of colours; the layer's marks are left out, as a drawing of Color by Value alone has no layer.
fn held(s: &mut Session, ids: &[u32]) -> Held {
    let listed = run(s, "data_graphic.list", json!({}));
    let d = doc(s);
    let mut out = Vec::new();
    for id in ids {
        facts(d, &layer_names(d), shape_of(d, 1, *id).expect("the square"), 0, &mut out);
        out.extend(cells_text(shape_of(d, 1, *id).expect("the square")));
    }
    (listed, (None, None), out)
}

/// `s` saved as `name`, and opened again.
fn through_a_file(s: &mut Session, dir: &Dir, name: &str) -> (Vec<u8>, Session) {
    let bytes = saved(s, dir, name);
    (bytes, opened(&dir.path(name)))
}

/// A reopened drawing saved by `file.save`, which writes it by the splice path, and opened again.
fn saved_once_more(s: &mut Session, dir: &Dir, name: &str) -> Session {
    run(s, "file.save", json!({}));
    opened(&dir.path(name))
}

// ---- case 1: an Icon Set's rules ------------------------------------------------------------------------------------------------------

/// In the definition master the rules of each Icon Set are `visDGField` rows by their operands, each once and ascending, then the field's row; the formula
/// `visDGCalloutIconNumber` refers to them; and none of DiaCraft's own rows is written.
fn check_the_rules_in_the_master(file: &Document) {
    let master = named(file, "Signals");
    let found = members(master);
    let names: Vec<&str> = found.iter().map(|m| m.name_u.as_deref().unwrap_or("")).collect();
    assert_eq!(names, ["Text callout", "Flags", "Traffic signal 1"], "the last item made first");
    let (flags, signal) = (found[1], found[2]);
    assert_eq!(field_values(signal), ["21", "25", "30", "42", "59", "{Progress}"], "the operand rows ascend, then the field's");
    assert_eq!(field_values(flags), ["f", "On", "x", "{Status}"], "the texts alphabetically, then the field's");
    let on = field_row_of(flags, "On");
    assert_eq!(row_formula(flags, &on), "\"On\"", "a text operand is a text between double quotes");
    for member in [signal, flags] {
        let chain = row_formula(member, "visDGCalloutIconNumber");
        assert!(chain.starts_with("IF(") && chain.contains("User.visDGField"), "{chain}");
    }
    assert_eq!(user_of(signal, "visDGCalloutItem").as_deref(), Some("19"), "an Icon Set at its own position");
    assert_eq!(user_of(flags, "visDGCalloutItem").as_deref(), Some("5"), "an Icon Set at the default position");
    assert_eq!(user_of(signal, "msvCalloutIconNumber").as_deref(), Some("3"), "the icon number of the style master Traffic signal 1");
    assert_eq!(rows_of_the_old_storage(master), Vec::<String>::new(), "none of the rows DiaCraft kept the rules in before");
}

/// On the page each Icon Set member holds its own `visDGField` row of the field, and its icon number is a formula over that row that works out the first rule that holds.
fn check_the_rules_on_the_page(file: &Document, host: u32) {
    for (style, field, icon) in [("Traffic signal 1", "Prop.Progress", "0"), ("Flags", "Prop.Status", "0")] {
        let found = member(file, host, style);
        let own = field_row_of(found, if style == "Flags" { "On" } else { "21" });
        assert_eq!(user_of(found, "msvCalloutIconNumber").as_deref(), Some(icon), "{style}: Progress 21 holds rule 1 and Status On holds rule 1");
        let chain = row_formula(found, "msvCalloutIconNumber");
        assert!(chain.starts_with("IF(") && chain.contains("User.visDGField"), "{style}: {chain}");
        let field_rows: Vec<String> = user_names(found).into_iter().filter(|n| row_formula(found, n).contains(field)).collect();
        assert_eq!(field_rows.len(), 1, "{style}: one row of its own refers to the field ({own}): {field_rows:?}");
    }
}

/// The formulas still calculate in the opened drawing: the icon follows Progress and Status.
fn check_the_icons_follow(s: &mut Session, host: u32) {
    let number = |s: &Session, style: &str| user_of(member(doc(s), host, style), "msvCalloutIconNumber");
    assert_eq!((number(s, "Traffic signal 1").as_deref(), number(s, "Flags").as_deref()), (Some("0"), Some("0")), "Progress 21, Status On");
    for (progress, want) in [("45", "4"), ("42", "-1")] {
        run(s, "shapedata.set", json!({"id": host, "row": "Progress", "value": progress}));
        assert_eq!(number(s, "Traffic signal 1").as_deref(), Some(want), "Progress {progress}");
    }
    run(s, "shapedata.set", json!({"id": host, "row": "Status", "value": "Off"}));
    assert_eq!(number(s, "Flags").as_deref(), Some("1"), "Off contains f");
}

#[test]
fn an_icon_set_rule_set_saves_as_field_rows_and_one_formula_and_opens_with_its_rules_and_icons() {
    let mut s = blank_session();
    let host = host_with_fields(&mut s, 3.0, "21", "On");
    signals(&mut s, host);
    let before = held(&mut s, &[host]);
    let dir = Dir::new();
    let (bytes, mut again) = through_a_file(&mut s, &dir, "rules.vsdx");
    let file = plain(&bytes);
    check_the_rules_in_the_master(&file);
    check_the_rules_on_the_page(&file, host);
    same_master(&file, doc(&s), "Signals");
    same_host(&file, doc(&s), host);
    every_row_has_its_part(&bytes);
    assert_same("opened", &before, &held(&mut again, &[host]));
    check_session(&again).unwrap();

    let mut third = saved_once_more(&mut again, &dir, "rules.vsdx");
    assert_same("saved again", &before, &held(&mut third, &[host]));
    check_the_rules_on_the_page(&plain(&dir.read("rules.vsdx")), host);
    check_the_icons_follow(&mut third, host);
}

// ---- case 2: Color by Value in the reference's form ------------------------------------------------------------------------------------

const STATUS_TEXT: &str = "1'{Status}'AD0('Off','RGB(10,20,30)','RGB(0,112,192)')('On','RGB(0,176,80)',u)('Away','Theme(RGB(191, 159, 64))',u)R0";
const PROGRESS_TEXT: &str = "1'{Progress}'0R0('50','100',u,u)('0','50','RGB(0,170,0)','RGB(255,255,255)')D0('21','RGB(255,0,0)',u)";

/// A Color by Value item is one `visDGColorItem` row of the definition's top group in the reference's text, and none of DiaCraft's own rows.
fn check_the_colour_rows(file: &Document) {
    for (name, want) in [("Statuses", STATUS_TEXT), ("Ranges", PROGRESS_TEXT)] {
        let rows = colour_texts(file, name);
        assert_eq!(rows.len(), 1, "{name}: one colour row: {rows:?}");
        assert_eq!(rows[0].1, want, "{name}: the row's text");
        assert_eq!(rows_of_the_old_storage(named(file, name)), Vec::<String>::new(), "{name}: none of the rows DiaCraft kept the item in before");
    }
}

#[test]
fn a_color_by_value_item_in_the_references_form_saves_and_opens_whole() {
    let mut c = colours();
    let (status, range) = (c.status, c.range);
    let before = held(&mut c.s, &[status, range]);
    let dir = Dir::new();
    let (bytes, mut again) = through_a_file(&mut c.s, &dir, "colours.vsdx");
    let file = plain(&bytes);
    check_the_colour_rows(&file);
    same_master(&file, doc(&c.s), "Statuses");
    same_master(&file, doc(&c.s), "Ranges");
    every_row_has_its_part(&bytes);
    assert_same("opened", &before, &held(&mut again, &[status, range]));
    let listed = run(&mut again, "data_graphic.list", json!({}));
    let items: Vec<&Json> = listed["definitions"].as_array().expect("definitions").iter().map(|d| &d["items"][0]).collect();
    assert_eq!(items.len(), 2);
    for item in items {
        assert_eq!(item["type"], "color_by_value");
        assert!(item["assignments"].as_array().is_some_and(|rows| !rows.is_empty()), "{item}");
    }

    let mut third = saved_once_more(&mut again, &dir, "colours.vsdx");
    assert_same("saved again", &before, &held(&mut third, &[status, range]));
    check_the_colour_rows(&plain(&dir.read("colours.vsdx")));
    check_session(&third).unwrap();
}

// ---- case 3: the host's rows -------------------------------------------------------------------------------------------------------------

/// The host holds `visDGCBVFill` (a formula over its field's row), `visDGOldColors`, a `FillForegnd` that refers to `visDGCBVFill` and a text colour on its `Character`
/// row as a formula; no User row says a text colour.
fn check_the_host_rows(file: &Document, status: u32, range: u32) {
    let host = shape_of(file, 1, status).expect("the status host");
    let fill = row_formula(host, "visDGCBVFill");
    assert!(fill.contains("Prop.Status") && fill.contains("STRSAME") && fill.contains("RGB(10,20,30)"), "{fill}");
    assert_eq!(user_of(host, "visDGOldColors").as_deref(), Some("0"));
    assert!(formula_text(host.sheet.cell("FillForegnd")).contains("User.visDGCBVFill"));
    assert!(formula_text(host.sheet.cell("FillBkgnd")).contains("User.visDGCBVFill"));
    let text = character_formula(host);
    assert!(text.contains("Prop.Status") && text.contains("RGB(0,112,192)"), "a formula on the Character row: {text}");
    assert!(user_names(host).iter().all(|n| !n.to_ascii_lowercase().contains("textcolor")), "a text colour has no User row");
    // The range host: the row with no fill follows the drawing's theme by calculation.
    let host = shape_of(file, 1, range).expect("the range host");
    let fill = row_formula(host, "visDGCBVFill");
    assert!(fill.contains("Prop.Progress") && fill.contains("THEMEVAL") && fill.contains("BLEND") && fill.contains("RGB(0,170,0)"), "{fill}");
    assert!(character_formula(host).contains("RGB(255,255,255)"), "{}", character_formula(host));
}

/// The colours as the reopened drawing shows them, and as a change of Shape Data moves them.
fn check_the_colours_follow(s: &mut Session, status: u32, range: u32) {
    assert_eq!((fill_row(s, status).as_deref(), character_colour(s, status).as_str()), (Some("#0a141e"), "#0070c0"), "Status Off");
    assert_eq!(
        (fill_row(s, range).as_deref(), character_colour(s, range).as_str()),
        (Some("#00aa00"), "#ffffff"),
        "Progress 21 is in the second range"
    );
    run(s, "shapedata.set", json!({"id": status, "row": "Status", "value": "On"}));
    assert_eq!(fill_row(s, status).as_deref(), Some("#00b050"), "Status On");
    assert_ne!(character_colour(s, status), "#0070c0", "the text colour the square had");
    run(s, "shapedata.set", json!({"id": range, "row": "Progress", "value": "75"}));
    let theme = fill_row(s, range).expect("a fill");
    assert!(theme.starts_with('#') && theme != "#00aa00", "the first range has no fill, so the theme's, mixed with white: {theme}");
    assert_ne!(character_colour(s, range), "#ffffff", "the first range sets no text colour");
}

#[test]
fn a_host_with_its_fill_formula_and_text_colours_saves_and_opens_and_the_colours_follow_the_data() {
    let mut c = colours();
    let (status, range) = (c.status, c.range);
    let before = held(&mut c.s, &[status, range]);
    let dir = Dir::new();
    let (bytes, mut again) = through_a_file(&mut c.s, &dir, "hosts.vsdx");
    let file = plain(&bytes);
    check_the_host_rows(&file, status, range);
    same_host(&file, doc(&c.s), status);
    same_host(&file, doc(&c.s), range);
    assert_same("opened", &before, &held(&mut again, &[status, range]));
    check_session(&again).unwrap();

    let mut third = saved_once_more(&mut again, &dir, "hosts.vsdx");
    assert_same("saved again", &before, &held(&mut third, &[status, range]));
    check_the_host_rows(&plain(&dir.read("hosts.vsdx")), status, range);
    check_the_colours_follow(&mut third, status, range);
    // The graphic taken off: the fill and the text colour the square had, as before it was given, though they went through two files.
    run(&mut third, "data_graphic.remove", json!({"ids": [status]}));
    assert_eq!(cells_text(&shape(&third, status)), c.before, "the cells as they were");
    assert!(user_names(&shape(&third, status)).iter().all(|n| n != "visDGCBVFill" && n != "visDGOldColors"));
    check_session(&third).unwrap();
}

// ---- case 4: the border ----------------------------------------------------------------------------------------------------------------------

/// The definition's first member is the border, a shape of no master and no sub-shape, and the page sheet says Show border.
fn check_the_border_in_the_master(file: &Document) {
    let master = named(file, "Boxed");
    assert_eq!(user_of_sheet(&master.sheet, "visDGShowBorder").as_deref(), Some("1"));
    let found = members(master);
    let names: Vec<&str> = found.iter().map(|m| m.name_u.as_deref().unwrap_or("")).collect();
    assert_eq!(names, ["Border rectangle", "Text callout", "Flags", "Traffic signal 1"], "the border first, then the items, the last made first");
    let border = found[0];
    assert!(border.children.is_empty() && border.master.is_none(), "a shape of no master and no sub-shape");
    for (row, want) in [("visDGCalloutItem", "Border"), ("visDGDefaultPos", "0"), ("visVersion", "15")] {
        assert_eq!(user_of(border, row).as_deref(), Some(want), "{row}");
    }
    assert!(user_of(border, "visDGMinBorderSize").is_some() && user_of(border, "visDGItemID").is_none());
}

fn user_of_sheet(sheet: &Sheet, row: &str) -> Option<String> {
    sheet.section(&SectionKey::new("User", None))?.row(&RowKey::name(row))?.cells.get("Value").map(text_of)
}

/// On the page the border is the host's first member, an instance of the border master with a default position and a least size of its own.
fn check_the_border_on_the_page(file: &Document, host: u32) {
    assert_eq!(
        child_masters(file, host),
        ["Border rectangle", "Text callout", "Flags", "Traffic signal 1"],
        "the border first among the host's members"
    );
    let border = member(file, host, "Border rectangle");
    let at = user_of(border, "visDGDefaultPos").unwrap_or_default();
    assert!(at.contains("5,2") || at.contains("5, 2"), "one less than the default position (6, 3): {at}");
    assert!(user_of(border, "visDGMinBorderSize").is_some(), "the member's own least size");
}

#[test]
fn the_border_member_of_show_border_saves_and_opens_first_among_the_members() {
    let mut s = blank_session();
    let host = host_with_fields(&mut s, 3.0, "21", "On");
    boxed(&mut s, host);
    let before = held(&mut s, &[host]);
    let dir = Dir::new();
    let (bytes, mut again) = through_a_file(&mut s, &dir, "border.vsdx");
    let file = plain(&bytes);
    check_the_border_in_the_master(&file);
    check_the_border_on_the_page(&file, host);
    same_master(&file, doc(&s), "Boxed");
    same_host(&file, doc(&s), host);
    every_row_has_its_part(&bytes);
    assert_same("opened", &before, &held(&mut again, &[host]));
    assert_eq!(run(&mut again, "data_graphic.list", json!({}))["definitions"][0]["show_border"], true);

    let mut third = saved_once_more(&mut again, &dir, "border.vsdx");
    assert_same("saved again", &before, &held(&mut third, &[host]));
    check_the_border_on_the_page(&doc_of_file(&dir, "border.vsdx"), host);
    check_session(&third).unwrap();
}

fn doc_of_file(dir: &Dir, name: &str) -> Document {
    plain(&dir.read(name))
}

// ---- the drawing of the release check ----------------------------------------------------------------------------------------------------

/// Writes the drawing of the three cases as `dg-more-items.vsdx` into the folder `DIACRAFT_DG_CHECK_FILES` names, for the tester who opens it in the reference application; nothing when it names none.
fn keep_for_tester(bytes: &[u8]) {
    let Some(dir) = std::env::var_os("DIACRAFT_DG_CHECK_FILES") else { return };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("dg-more-items.vsdx"), bytes).unwrap();
}

#[test]
fn the_drawing_of_the_release_check_holds_the_icons_the_border_and_both_colour_hosts_and_opens_the_same() {
    let mut s = blank_session();
    let boxed_host = host_with_fields(&mut s, 3.0, "21", "On");
    let status = host_with_fields(&mut s, 9.0, "21", "Off");
    let range = host_with_fields(&mut s, 15.0, "21", "On");
    boxed(&mut s, boxed_host);
    define_and_give(&mut s, "Statuses", json!({"items": [status_item()]}), status);
    define_and_give(&mut s, "Ranges", json!({"items": [progress_item()]}), range);
    let ids = [boxed_host, status, range];
    let before = held(&mut s, &ids);
    let dir = Dir::new();
    let (bytes, mut again) = through_a_file(&mut s, &dir, "check.vsdx");
    keep_for_tester(&bytes);
    let file = plain(&bytes);
    check_the_border_in_the_master(&file);
    check_the_border_on_the_page(&file, boxed_host);
    check_the_colour_rows(&file);
    check_the_host_rows(&file, status, range);
    for name in ["Boxed", "Statuses", "Ranges"] {
        same_master(&file, doc(&s), name);
    }
    assert_same("opened", &before, &held(&mut again, &ids));
    check_session(&again).unwrap();
}
