//! A custom colour set: a `ColorSchemeIndex` of
//! 65535, whose colours are the `User` rows of the master that the cell's `USE` call names. Everything is composed in code.

use std::sync::Arc;

use diacraft_calc::{Budget, CellAddress, EvalCtx, EvalOptions, Evaluator};
use diacraft_doc::{CellAddr, Document, Owner, RowKey, ShapeRef, SheetRef, Theme};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use diacraft_testkit::theme::{ThemeXml, scheme_clr, solid};

use crate::{E, mismatch, probe_addr};

const FIVE: [&str; 5] = ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"];

const HARBOUR: &str = "{11111111-2222-4333-8444-555555555555}";
const MEADOW: &str = "{66666666-7777-4888-9999-AAAAAAAAAAAA}";

/// The nine colour rows and the seven variant colour rows.
const ROWS: [&str; 16] = [
    "msvThemeDarkColor",
    "msvThemeLightColor",
    "msvThemeAccentColor",
    "msvThemeAccentColor2",
    "msvThemeAccentColor3",
    "msvThemeAccentColor4",
    "msvThemeAccentColor5",
    "msvThemeAccentColor6",
    "msvThemeBackgroundColor",
    "msvThemeVariantColor1",
    "msvThemeVariantColor2",
    "msvThemeVariantColor3",
    "msvThemeVariantColor4",
    "msvThemeVariantColor5",
    "msvThemeVariantColor6",
    "msvThemeVariantColor7",
];

/// Colours that tell the sets and their rows apart: the set number, then the row twice.
fn colour_of(set: u8, row: usize) -> String {
    format!("#{set:02X}{:02X}{:02X}", row * 10 + 1, row + 1)
}

fn master(name: &str, set: u8) -> MasterBuilder {
    let shape =
        ROWS.iter().enumerate().fold(ShapeBuilder::new(5), |s, (k, row)| s.row_cell("User", None, RowKey::name(row), "Value", &colour_of(set, k)));
    MasterBuilder::new().name(name).shape(shape)
}

fn col(hex: &str) -> E {
    let hex = hex.trim_start_matches('#');
    let byte = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).unwrap();
    E::Col(byte(0), byte(2), byte(4))
}

/// A drawing with the theme 40, two custom sets (`Harbour`, master 1, set number 0xA0; `Meadow`, master 2, 0xB0) with a part each, and one
/// page whose sheet holds `scheme` as its colour scheme. The shape reads the page.
fn drawing(scheme: &str, formula: &str) -> Document {
    let shape =
        FIVE.iter().fold(ShapeBuilder::new(1), |s, n| s.cell(n, "65534")).row_formula("User", None, RowKey::name("Probe"), "Value", formula, "0");
    let page = ["ThemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"].iter().fold(PageBuilder::new(), |p, n| p.cell(n, "40"));
    let page = page.formula("ColorSchemeIndex", scheme, "65535").shape(shape);
    let mut doc = DocBuilder::new().master(1, master("Harbour", 0xA0)).master(2, master("Meadow", 0xB0)).page(1, page).build();
    for (at, guid) in [HARBOUR, MEADOW].iter().enumerate() {
        std::sync::Arc::make_mut(doc.masters.get_mut(at).unwrap()).unique_id = Some((*guid).into());
    }
    doc.themes.push(ThemeXml::default().part());
    doc.themes.push(ThemeXml::default().custom_part(HARBOUR));
    doc.themes.push(ThemeXml::default().custom_part(MEADOW));
    doc
}

fn shape_probe() -> CellAddress {
    CellAddress::new(SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0)), probe_addr())
}

fn eval_at(doc: &Document, at: &CellAddress) -> (diacraft_calc::Value, u64) {
    let mut ctx = EvalCtx::new(EvalOptions::default(), Budget::default());
    let value = Evaluator::new(doc, &mut ctx).evaluate(at);
    (value, ctx.stats.theme_fallbacks)
}

fn expect(id: &str, got: diacraft_calc::Value, want: E) {
    if let Some(why) = mismatch(&got, &want) {
        panic!("{id}: {why}");
    }
}

/// The colours of set `set`, by the calls a theme formula makes: the name, and the row of the master that answers.
fn answers(scheme: &str, set: u8, id: &str) {
    for (formula, row) in [
        ("THEMEVAL(\"Dark\")", 0),
        ("THEMEVAL(\"Light\")", 1),
        ("THEMEVAL(\"AccentColor\")", 2),
        ("THEMEVAL(\"AccentColor3\")", 4),
        ("THEMEVAL(\"AccentColor6\")", 7),
        ("THEMEVAL(\"BackgroundColor\")", 8),
        ("THEMEVAL(\"VariantColor4\")", 12),
        // By Quick Style number: 4 is the third accent, 8 the background, 103 and 203 the fourth variant colour.
        ("THEMEVAL(4)", 4),
        ("THEMEVAL(8)", 8),
        ("THEMEVAL(103)", 12),
        ("THEMEVAL(203)", 12),
    ] {
        let (got, _) = eval_at(&drawing(scheme, formula), &shape_probe());
        expect(&format!("{id} {formula}"), got, col(&colour_of(set, row)));
    }
}

#[test]
fn the_colours_are_those_of_the_master_the_cell_names_and_not_of_the_first_part_numbered_65535() {
    answers("USE(\"Meadow\")+65281", 0xB0, "TV");
    answers("USE(\"Harbour\")+65281", 0xA0, "THEMEVAL");
}

#[test]
fn a_bare_use_and_a_braced_unique_id_name_the_master_too() {
    answers("USE(\"Meadow\")", 0xB0, "bare");
    answers(&format!("USE({MEADOW})+65281"), 0xB0, "guid");
}

#[test]
fn a_color_scheme_index_that_is_a_bare_use_holds_65535_and_other_use_cells_hold_254() {
    let doc = drawing("USE(\"Meadow\")", "0");
    let page = CellAddress::new(SheetRef::Page(1), CellAddr::direct("ColorSchemeIndex"));
    expect("TV", eval_at(&doc, &page).0, E::N(65_535.0));
    let (mut doc, at) = (drawing("USE(\"Meadow\")+65281", "USE(\"Meadow\")"), shape_probe());
    expect("USE", eval_at(&doc, &at).0, E::N(254.0));
    expect("arithmetic", eval_at(&doc, &page).0, E::N(65_535.0));
    doc.themes = diacraft_doc::SharedVec::from_vec(Vec::new());
    expect("arithmetic with no part", eval_at(&doc, &page).0, E::N(65_535.0));
}

#[test]
fn a_missing_master_leaves_the_themes_own_colours_and_is_counted() {
    let (got, fallbacks) = eval_at(&drawing("USE(\"Gone\")+65281", "THEMEVAL(\"AccentColor3\")"), &shape_probe());
    expect("TV", got, col("214365"));
    assert!(fallbacks > 0);
    // A constant 65535 names no master either.
    let mut doc = drawing("0", "THEMEVAL(\"AccentColor3\")");
    let page = std::sync::Arc::make_mut(doc.pages.get_mut(0).unwrap());
    std::sync::Arc::make_mut(&mut page.sheet)
        .cells
        .insert(diacraft_doc::CellName::new("ColorSchemeIndex"), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("65535")));
    let (got, fallbacks) = eval_at(&doc, &shape_probe());
    expect("TV", got, col("214365"));
    assert!(fallbacks > 0);
}

#[test]
fn a_shape_with_a_set_of_its_own_reads_its_own_master() {
    let mut doc = drawing("USE(\"Meadow\")+65281", "THEMEVAL(\"AccentColor3\")");
    let page = std::sync::Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let shape = std::sync::Arc::make_mut(page.shapes.get_mut(0).unwrap());
    std::sync::Arc::make_mut(&mut shape.sheet).cells.insert(
        diacraft_doc::CellName::new("ColorSchemeIndex"),
        diacraft_doc::Cell::with_formula("USE(\"Harbour\")+65281", Some(diacraft_doc::Value::from_text("65535"))),
    );
    expect("own", eval_at(&doc, &shape_probe()).0, col(&colour_of(0xA0, 4)));
}

// ---- a colour set's copy of a theme -----------------------------------------------------------------------------------------------

/// The theme 40, its first fill the scheme's light colour, and the copy of it that a colour set makes: the same numbers but the colour scheme's,
/// which is 1102, with other colours (`lt1` `#aabbcc`, `accent3` `#778899`).
fn own_and_copy() -> (Arc<Theme>, Arc<Theme>) {
    let mut own = ThemeXml::default();
    own.fills[0] = solid(&scheme_clr("lt1", &[]));
    let mut copy = own.clone();
    copy.colours[1] = "AABBCC";
    copy.colours[6] = "778899";
    (own.part(), copy.colour_copy_part(1102))
}

#[test]
fn a_list_entry_is_read_from_the_part_that_carries_the_pages_colour_scheme() {
    // Two parts carry the page's theme, effect and connector numbers. The part whose colour scheme the page selects answers, whichever comes first.
    for (colours, copy_first, want) in [("1102", false, "aabbcc"), ("1102", true, "aabbcc"), ("40", false, "fefefe"), ("40", true, "fefefe")] {
        let shape = FIVE.iter().fold(ShapeBuilder::new(1), |s, n| s.cell(n, "65534")).cell("QuickStyleFillMatrix", "1").row_formula(
            "User",
            None,
            RowKey::name("Probe"),
            "Value",
            "THEMEVAL(\"FillColor\")",
            "0",
        );
        let page =
            ["ThemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"].iter().fold(PageBuilder::new(), |p, n| p.cell(n, "40"));
        let mut doc = DocBuilder::new().page(1, page.cell("ColorSchemeIndex", colours).shape(shape)).build();
        let (own, copy) = own_and_copy();
        for part in if copy_first { [copy, own] } else { [own, copy] } {
            doc.themes.push(part);
        }
        expect(&format!("{colours} copy first {copy_first}"), eval_at(&doc, &shape_probe()).0, col(want));
    }
}

#[test]
fn a_missing_custom_set_leaves_the_themes_own_colours_and_not_a_colour_sets_copy() {
    let mut doc = drawing("USE(\"Gone\")+65281", "THEMEVAL(\"AccentColor3\")");
    let (own, copy) = own_and_copy();
    doc.themes = diacraft_doc::SharedVec::from_vec(vec![copy, own]);
    let (got, fallbacks) = eval_at(&doc, &shape_probe());
    expect("TV", got, col("214365"));
    assert!(fallbacks > 0);
}
