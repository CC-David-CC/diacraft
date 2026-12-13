//! What `shapedata.types` offers the Define Shape Data dialog: each type's format
//! menu (the picture a pick writes and the words it shows), which of the Language, Calendar and List formats controls each type leaves live, and the calendars a date field offers.

use diacraft_calc::{decode, field_picture, field_text};
use serde_json::{Value as Json, json};

use crate::shapedata::{define, fields, refused, shape};
use crate::{blank_session, run};

/// The type `id` of an answer of `shapedata.types`.
fn of<'a>(answer: &'a Json, id: &str) -> &'a Json {
    answer["types"].as_array().unwrap().iter().find(|t| t["id"] == id).unwrap()
}

/// A type's format menu as `(picture, label)` pairs, in its order.
fn menu(answer: &Json, id: &str) -> Vec<(String, String)> {
    of(answer, id)["formats"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| (f["picture"].as_str().unwrap().to_owned(), f["label"].as_str().unwrap().to_owned()))
        .collect()
}

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter().map(|(picture, label)| ((*picture).to_owned(), (*label).to_owned())).collect()
}

/// What the one field `name` of shape `id` shows.
fn shown(s: &mut diacraft_engine::Session, id: u32, name: &str) -> String {
    let all = fields(s, id);
    all.iter().find(|f| f["row"] == name).unwrap()["shown"].as_str().unwrap().to_owned()
}

/// A string offers three formats by name, and UPPERCASE shows the value in capitals.
#[test]
fn a_string_offers_normal_uppercase_and_lowercase() {
    let mut s = blank_session();
    let answer = run(&mut s, "shapedata.types", json!({}));
    assert_eq!(menu(&answer, "string"), pairs(&[("@", "Normal"), ("@+", "UPPERCASE"), ("@-", "lowercase")]));
    let id = shape(&mut s);
    define(&mut s, id, json!([{"label": "Part", "name": "Part", "format": "@+", "value": "Pump"}]));
    assert_eq!(shown(&mut s, id, "Part"), "PUMP");
}

/// The eight number entries of in a drawing whose unit is labelled `unit`.
fn number_menu(unit: &str) -> Vec<(String, String)> {
    let with = |words: &str, number: &str| format!("{words} ({number} {unit})");
    [
        ("0.####", "General".to_owned()),
        ("0.#### u", "General units".to_owned()),
        ("0", "Whole number (3)".to_owned()),
        ("0 u", with("Whole number w/ units", "3")),
        ("0.00", "Floating pt (2.75)".to_owned()),
        ("0.00 u", with("Floating pt w/ units", "2.75")),
        ("0 #/#", "Fraction (2 3/4)".to_owned()),
        ("0 #/# u", with("Fraction w/ units", "2 3/4")),
    ]
    .into_iter()
    .map(|(picture, label)| (picture.to_owned(), label))
    .collect()
}

/// A number offers eight formats whose examples are the sample 2.75 in the drawing's unit.
#[test]
fn a_number_offers_eight_formats_whose_examples_are_in_the_drawings_unit() {
    let mut s = blank_session();
    let inches = run(&mut s, "shapedata.types", json!({}));
    assert_eq!(menu(&inches, "number"), number_menu("in."));
    run(&mut s, "page.units", json!({"units": "CM"}));
    let metric = run(&mut s, "shapedata.types", json!({}));
    assert_eq!(menu(&metric, "number"), number_menu("cm."));
    assert_eq!(menu(&metric, "number")[3].1, "Whole number w/ units (3 cm.)");
    // The unit is that of the page asked for, and of the first page that is not a background when none is.
    let second = run(&mut s, "page.add", json!({}))["id"].as_u64().unwrap();
    run(&mut s, "page.units", json!({"page": second, "units": "MM"}));
    assert_eq!(menu(&run(&mut s, "shapedata.types", json!({"page": second})), "number"), number_menu("mm."));
    assert_eq!(menu(&run(&mut s, "shapedata.types", json!({})), "number"), number_menu("cm."));
    // A page whose measurements are in feet and inches shows the sample in inches: a compound unit has no short label of its own.
    run(&mut s, "page.units", json!({"page": second, "units": "F_I"}));
    assert_eq!(menu(&run(&mut s, "shapedata.types", json!({"page": second})), "number"), number_menu("in."));
    let words = refused(&mut s, "shapedata.types", json!({"page": 999}));
    assert!(words.contains("999"), "{words}");
}

/// Picking Floating pt (2.75) writes the picture as it is, and the field shows through it.
#[test]
fn a_picked_number_picture_shows_the_value_through_it() {
    let mut s = blank_session();
    let id = shape(&mut s);
    define(&mut s, id, json!([{"label": "Size", "name": "Size", "type": "number", "format": "0.00", "value": "3.14159"}]));
    assert_eq!(shown(&mut s, id, "Size"), "3.14");
}

/// The table: the picture a pick writes and the example Sunday 3 October 1993, 5:00:00 PM shows through it.
const DATE_MENU: [(&str, &str); 17] = [
    ("{{M/d/yyyy}}", "10/3/1993"),
    ("{{dddd, MMMM d, yyyy}}", "Sunday, October 3, 1993"),
    ("{{MMMM d, yyyy}}", "October 3, 1993"),
    ("{{M/d/yy}}", "10/3/93"),
    ("{{yyyy-MM-dd}}", "1993-10-03"),
    ("{{d-MMM-yy}}", "3-Oct-93"),
    ("{{M.d.yyyy}}", "10.3.1993"),
    ("{{MMM. d, yy}}", "Oct. 3, 93"),
    ("{{D MMMM yyyy}}", "3 October 1993"),
    ("{{MMMM yy}}", "October 93"),
    ("{{MMM-yy}}", "Oct-93"),
    ("{{M/d/yyyy h:mm am/pm}}", "10/3/1993 5:00 PM"),
    ("{{M/d/yyyy h:mm:ss am/pm}}", "10/3/1993 5:00:00 PM"),
    ("{{h:mm am/pm}}", "5:00 PM"),
    ("{{h:mm:ss am/pm}}", "5:00:00 PM"),
    ("{{HH:mm}}", "17:00"),
    ("{{HH:mm:ss}}", "17:00:00"),
];

/// A date offers seventeen formats, each written between double braces and shown as the example.
#[test]
fn a_date_offers_the_seventeen_pictures_each_shown_on_the_sample_day() {
    let mut s = blank_session();
    let answer = run(&mut s, "shapedata.types", json!({}));
    assert_eq!(menu(&answer, "date"), pairs(&DATE_MENU));
}

/// The entries are the field picture codes 200 to 216 in order, spelled out; 201, 213 and 214 differ from the table where the table does not show what the menu shows.
#[test]
fn the_date_entries_show_what_the_field_picture_codes_200_to_216_show() {
    let sample = decode("1993-10-03T17:00:00", Some("DATE"), None);
    for (code, (_, label)) in (200_u32..).zip(DATE_MENU) {
        if !matches!(code, 201 | 213 | 214) {
            assert_eq!(field_text(&sample, &field_picture(code), None).as_deref(), Some(label), "code {code}");
        }
    }
}

/// A date field whose format is the picked `{{yyyy-MM-dd}}` shows the value in that form.
#[test]
fn a_date_picture_between_double_braces_shows_the_value() {
    let mut s = blank_session();
    let id = shape(&mut s);
    define(&mut s, id, json!([{"label": "Due", "name": "Due", "type": "date", "format": "{{yyyy-MM-dd}}", "value": "2026-03-04"}]));
    assert_eq!(shown(&mut s, id, "Due"), "2026-03-04");
}

/// A project rule until census ask 1: a duration offers seven elapsed pictures by name, and each shows the span.
#[test]
fn a_duration_offers_seven_elapsed_pictures_that_show_the_span() {
    let mut s = blank_session();
    let answer = run(&mut s, "shapedata.types", json!({}));
    assert_eq!(
        menu(&answer, "duration"),
        pairs(&[
            ("[w]", "Weeks"),
            ("[d]", "Days"),
            ("[h]", "Hours"),
            ("[m]", "Minutes"),
            ("[s]", "Seconds"),
            ("[h]:mm", "Hours and minutes (1:23)"),
            ("[m]:ss", "Minutes and seconds (0:12)"),
        ])
    );
    let id = shape(&mut s);
    // A picture, the value as typed and what it shows.
    let cases = [
        ("[w]", "3 weeks", "3"),
        ("[d]", "3 weeks", "21"),
        ("[h]", "1.5", "36"),
        ("[m]", "1.5 hours", "90"),
        ("[s]", "2 min", "120"),
        ("[h]:mm", "90 min", "1:30"),
        ("[m]:ss", "90 seconds", "1:30"),
    ];
    let list: Vec<Json> = cases
        .iter()
        .enumerate()
        .map(|(n, (picture, value, _))| json!({"label": format!("D{n}"), "name": format!("D{n}"), "type": "duration", "format": picture, "value": value}))
        .collect();
    define(&mut s, id, json!(list));
    for (n, (picture, value, expected)) in cases.iter().enumerate() {
        assert_eq!(shown(&mut s, id, &format!("D{n}")), *expected, "{picture} of {value}");
    }
}

/// The currency menu keeps the forms the program has until census ask 1 reads the reference's eight.
#[test]
fn a_currency_keeps_its_two_forms_until_the_menu_is_read() {
    let mut s = blank_session();
    let answer = run(&mut s, "shapedata.types", json!({}));
    assert_eq!(menu(&answer, "currency"), pairs(&[("0", "0"), ("0.00", "0.00")]));
}

/// Which of the three controls each type leaves live, and no menu where the List formats button is greyed.
#[test]
fn each_type_says_which_of_language_calendar_and_list_formats_are_live() {
    let mut s = blank_session();
    let answer = run(&mut s, "shapedata.types", json!({}));
    // (type, Language, Calendar, List formats)
    let table = [
        ("string", true, false, true),
        ("number", false, false, true),
        ("currency", false, false, true),
        ("date", true, true, true),
        ("duration", false, false, true),
        ("boolean", false, false, false),
        ("fixed_list", true, false, false),
        ("variable_list", true, false, false),
    ];
    for (id, language, calendar, list_formats) in table {
        assert_eq!(of(&answer, id)["live"], json!({"language": language, "calendar": calendar, "list_formats": list_formats}), "{id}");
        assert_eq!(menu(&answer, id).is_empty(), !list_formats, "{id}: a menu only where the button is live");
    }
}

/// A date field offers Gregorian, and the other calendar of the table the field holds.
#[test]
fn a_dates_calendar_list_is_gregorian_and_the_calendar_the_field_holds() {
    let mut s = blank_session();
    let mut offered = |params: Json| run(&mut s, "shapedata.types", params)["date_calendars"].clone();
    let gregorian = json!([{"code": 0, "name": "Gregorian"}]);
    assert_eq!(offered(json!({})), gregorian);
    assert_eq!(offered(json!({"calendar": 0})), gregorian);
    assert_eq!(offered(json!({"calendar": 4})), json!([{"code": 0, "name": "Gregorian"}, {"code": 4, "name": "Japanese Emperor"}]));
    assert_eq!(offered(json!({"calendar": 13})), json!([{"code": 0, "name": "Gregorian"}, {"code": 13, "name": "Um-al-Qura"}]));
    // A number past the table that a file holds has no name to show: the field keeps it all the same.
    assert_eq!(offered(json!({"calendar": 99})), gregorian);
    // The fourteen names stay in the answer for a program.
    assert_eq!(run(&mut s, "shapedata.types", json!({}))["calendars"].as_array().unwrap().len(), 14);
}
