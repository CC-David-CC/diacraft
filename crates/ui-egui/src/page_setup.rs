//! Page Setup from the window: what the Design tab's Page Setup group shows of the page on view, and the Page Setup dialog.
//!
//! The group's controls (Orientation, Size, Auto Size) send the engine's page commands (`page.orientation`, `page.size`, `page.auto_size`;
//! `docs/editing-commands.md` "Page setup") and are marked from `page.setup`'s state, read once for each revision of the drawing
//! ([`DiacraftApp::refresh_page_view`]). **The dialog** has the tabs of (Print Setup, Page Size, Drawing Scale, Page
//! Properties, Layout and Routing, Alt Text). It works on a **draft**: nothing reaches the drawing until OK, which sends what the person changed as
//! the page commands (one command, or one `command.batch` that is one undo step), and Cancel or Escape sends nothing. **The Layout and Routing tab**
//! (`page_setup/routing.rs`, its Spacing dialog `routing_spacing.rs` and its preview `routing_preview.rs`) reads `page.routing` and adds a
//! `page.set_routing` and a `connector.line_jumps` to what OK sends, always in a batch. **The Alt Text tab** (`page_setup/alt_text.rs`) holds the page's Title and Description and
//! adds a `page.alt_text` with the text that was changed. **The Drawing Scale tab** has three
//! choices, one under the other: **No scale (1:1)**, **Pre-defined scale** with a family box over a scale box, and **Custom scale** with its two lengths
//! and their units; the boxes of a choice that is not made are greyed. Choosing a family fills the scale box with the family's first scale, as the
//! census saw on a Letter and an A4 page alike (census answer CM3). **Pre-defined scale opens on Metric, 1 : 1000, whatever the page's units** (R13,
//! census answer), on a page with no scale or a custom one. OK sends one `page.scale` when the choice differs from the page's. **The Page Size
//! tab** has the choices in the order, **Let DiaCraft expand the page as needed** (`page.auto_size`), **Pre-defined
//! size** with a family box over a size box of that family's sizes, **Custom size**, **Same as printer paper size** and **Size to fit drawing
//! contents**; choosing a family fills the size box, and choosing a size sets the draft. **The Preview** (`page_setup/preview.rs`) is on
//! the Print Setup, Page Size and Drawing Scale tabs: the printer paper with the drawing page on it and the lines Printer paper, Drawing page and
//! Print zoom, read from the draft.
//!
//! **A page not made yet** (the census's F375 point): Insert › New Page › Background Page... opens the dialog on Page
//! Properties for a background page that does not exist until OK. The draft starts from the setup of the page on view (which `page.add`'s `like` copies), with
//! Type Background, the name `Background-N` for the first N no page is called by, and no background of its own. **The name stays what the dialog offered when it opened,
//! whatever the Type is switched to** (owner ruling 2026-12-12, census part 60 addendum 1): a dialog for a new foreground page (`window.pageSetup` with `new`
//! `foreground`; no menu item opens it) offers `Page-N`, the name a new page is given, and keeps it when the Type is switched to Background. OK sends a `page.add` with the name, the Type
//! and `like`, then what the person changed on the other tabs for the page it makes, all in one `command.batch` labelled Add background page (one undo step);
//! Cancel and Escape make nothing. `page.add` from a script never opens the dialog. The box "Open page in new window" is drawn quiet and clear: DiaCraft has one
//! drawing window.
//!
//! **What the Print Setup tab cannot change yet** (the engine has no command for any of it: left print margins and centring out and the
//! printing task reads the cells without writing them): print zoom (`ScaleX`, `OnPage`, `PagesX`, `PagesY`), the four margins, centring and the
//! grid. They are drawn quiet, with the values the page's cells hold.
//!
//! **The Page Properties tab's Measurement units list** (owner ruling 2026-11-30) is live: the twenty units of
//! `diacraft_engine::lengths::MEASURE_UNITS`, in that order. It opens on the page's units (its `DrawingScale`'s `U`), and until the person chooses there it follows a scale chosen
//! on the Drawing Scale tab, whose `page.scale` gives the page that scale's unit. A choice is sent on OK as a `page.units` after the `page.scale`, so it wins; it changes the units
//! the rulers, Size & Position and the snap labels count in, and not the scale.
//!
//! Choices no specification settles (ours): the dialog applies on OK and not as it goes; **the Custom size boxes are read and shown in the unit the page measures in when that is a unit of paper** (inches, millimetres, centimetres, points,
//! picas, ciceros or didots), **and otherwise in inches on a page of feet, yards or miles and in millimetres on a page of meters or kilometres** (says
//! their units are the Measurement units of the Page Properties tab, and a custom size is a length on paper), the unit named beside them, a plain number typed in them is of that unit, a length typed with a unit (`10 in`, `25 cm`) is taken in
//! it, and a unit chosen on the Page Properties tab with the dialog open shows the same size in the new one; turning the orientation on
//! the Page Size tab swaps the two typed sizes; Insert in the page tab's menu makes the page first and opens the dialog on it (the reference app opens the dialog
//! first, which needs a page that does not exist yet); while Pre-defined scale is chosen, the greyed Custom scale boxes show the chosen scale's drawing
//! length in the largest unit of their list in which it is a whole number (1 : 1000 reads 1 mm = 1 m, as the census read it); **the Page Size tab** opens on the family that holds the page's size with that size chosen, on Custom size when no family
//! holds it, and on Let DiaCraft expand the page as needed when the page grows by itself; the family box and the size box on a page with no named
//! size show Metric (ISO) and A4 on a metric page and Standard and Letter on any other; choosing a family chooses no size; **a size chosen turns Auto
//! Size off** (the five are one set of choices); Same as printer paper size gives the page the size of the paper the draft holds, held its way; the
//! two boxes are greyed unless Pre-defined size is chosen, and the size box is a box like the Drawing Scale tab's (R4 says "a size list"; a list
//! of every size does not fit the dialog beside the Preview); R4 does not settle where Same as printer paper size and Size to fit drawing contents sit:
//! they follow Custom size, as R4 lists them.
//!
//! **Size to fit drawing contents** (owner ruling 2026-11-30) sets the draft: OK sends a `page.fit_to_drawing` after the drawing scale and
//! the units, in the dialog's one undo step, so the page is fitted at the scale the draft chooses, and the engine turns Auto Size off. The
//! Preview shows the fitted page before OK: the size `diacraft_engine::draw::plan_fit` gives at the draft's scale, read once for each scale the draft holds and each
//! revision of the drawing. Ours:
//! the choice is quiet on a page that has no shape but guides (a page not made yet has none), and with it chosen the Page orientation buttons send nothing, as
//! the fit gives the page the way its shapes are.

use diacraft_engine::draw::paper::{Orientation, PAPERS, SCALES, SIZES, ScalePreset, SizePreset, paper, scale_family, size_preset};
use diacraft_engine::draw::{PageSetup, length_unit, read_setup};
use diacraft_engine::lengths::{MEASURE_UNITS, measure_unit, short_name};
use diacraft_engine::stencil::Units;
use diacraft_engine::{EngineError, Result, shown, undo_label};
use diacraft_render::print::PrintSetup;
use diacraft_units::Unit;
use egui::{Context, Id, Key, Modifiers, RichText, Ui};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::measure::{length_text, parse_length};
use crate::theme::{self, Tokens, size};

mod alt_text;
mod preview;
mod routing;
mod routing_preview;
mod routing_spacing;

/// The tabs of the dialog, in the order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogTab {
    PrintSetup,
    PageSize,
    DrawingScale,
    PageProperties,
    LayoutAndRouting,
    AltText,
}

impl DialogTab {
    pub const ALL: [DialogTab; 6] = [
        DialogTab::PrintSetup,
        DialogTab::PageSize,
        DialogTab::DrawingScale,
        DialogTab::PageProperties,
        DialogTab::LayoutAndRouting,
        DialogTab::AltText,
    ];

    /// The tab's label.
    pub const fn name(self) -> &'static str {
        match self {
            DialogTab::PrintSetup => "Print Setup",
            DialogTab::PageSize => "Page Size",
            DialogTab::DrawingScale => "Drawing Scale",
            DialogTab::PageProperties => "Page Properties",
            DialogTab::LayoutAndRouting => "Layout and Routing",
            DialogTab::AltText => "Alt Text",
        }
    }

    /// The tab labelled `name`, in any case.
    pub fn from_name(name: &str) -> Option<DialogTab> {
        DialogTab::ALL.into_iter().find(|t| t.name().eq_ignore_ascii_case(name.trim()))
    }
}

/// The kind of page a dialog for a page **not made yet** makes on OK: `window.pageSetup`'s `new`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NewPage {
    Background,
    Foreground,
}

impl NewPage {
    /// The word `window.pageSetup` takes and the window state tells.
    pub const fn word(self) -> &'static str {
        match self {
            NewPage::Background => "background",
            NewPage::Foreground => "foreground",
        }
    }

    /// The kind named `word`, in any case.
    pub fn from_word(word: &str) -> Option<NewPage> {
        [NewPage::Background, NewPage::Foreground].into_iter().find(|kind| kind.word().eq_ignore_ascii_case(word.trim()))
    }
}

/// What a dialog for a page not made yet holds besides the draft.
#[derive(Clone, Debug)]
struct Fresh {
    /// The kind of page asked for: it decides the name the dialog offers when it opens (`Background-N` or `Page-N`) and which Type the draft starts with. The name is
    /// not changed when the Type is switched (owner ruling 2026-12-12, census part 60 addendum 1).
    asked: NewPage,
}

/// The `ID` the next page added to `doc` gets: the document gives a page the `ID` after the highest (`Document::add_page`). No page has it, so a command
/// that names it in the batch that makes the page meets only that page; were the document to give another, the command would be refused, and the batch with it.
/// `None` when no `ID` is left.
fn next_page_id(doc: &diacraft_engine::doc::Document) -> Option<u32> {
    doc.pages.iter().map(|p| p.id).max().map_or(Some(1), |highest| highest.checked_add(1))
}

/// The name a new background page is given in the dialog: `Background-N` for the first N from 1 that no page is called by, its name or its universal name, without
/// regard to case. A page holds two names, so among twice as many numbers as there are pages, and one more, one is free.
fn background_name(doc: &diacraft_engine::doc::Document) -> String {
    let taken: std::collections::HashSet<String> = doc
        .pages
        .iter()
        .flat_map(|p| std::iter::once(&p.name).chain(p.name_u.as_ref()))
        .map(|name| diacraft_engine::doc::page_name_key(name))
        .collect();
    let tries = doc.pages.len().saturating_mul(2).saturating_add(1);
    (1..=tries)
        .map(|n| format!("Background-{n}"))
        .find(|name| doc.check_free_page_name(name, None).is_ok() && !taken.contains(&diacraft_engine::doc::page_name_key(name)))
        .unwrap_or_else(|| "Background".to_owned())
}

/// The units a custom drawing scale is given in (the engine's `length_unit`), as the dialog's lists spell them.
const UNITS: [&str; 8] = ["in", "ft", "yd", "mi", "mm", "cm", "m", "km"];

/// The most characters a typed number takes in the dialog.
const FIELD_CHARS: usize = 64;

/// The most characters a page's name takes in the dialog: a page name has at most 31 characters (the engine refuses a longer one).
const NAME_CHARS: usize = diacraft_engine::doc::MAX_PAGE_NAME_CHARS;

/// The tallest the Measurement units list opens, in points: room for its twenty rows, so none is behind a scroll.
const UNITS_LIST_HEIGHT: f32 = 520.0;

/// The most background pages the Background box lists.
const MAX_BACKGROUNDS_LISTED: usize = 500;

/// The scale of no family: `No scale (1:1)`, a choice of its own on the Drawing Scale tab.
const NO_SCALE: &str = "none";

/// The family of `DrawingScaleType` the family box opens on when the page has no listed scale: Metric, whatever the page's units (census answer
const METRIC: u8 = 4;

/// How far the family box and the scale box sit in from the left, under their choice; how wide they are; the most a list of them shows before it
/// scrolls.
const SCALE_INDENT: f32 = 22.0;
const SCALE_BOX_W: f32 = 220.0;
const SCALE_LIST_H: f32 = 240.0;

/// How wide a Page size (in measurement units) box is: room for `3 ft. 6.25 in.` and `10500 mm`.
const REAL_BOX_W: f32 = 96.0;

/// The Drawing Scale tab's three choices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ScaleOption {
    /// No scale (1:1).
    None,
    /// Pre-defined scale: a family and a scale of it.
    Predefined,
    /// Custom scale: a length on paper and the length it stands for.
    Custom,
}

impl ScaleOption {
    /// The word the window reports (`pageSetupScale`'s `choice`).
    const fn word(self) -> &'static str {
        match self {
            ScaleOption::None => "none",
            ScaleOption::Predefined => "predefined",
            ScaleOption::Custom => "custom",
        }
    }
}

/// The Page Size tab's choices, in the order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SizeOption {
    /// Let DiaCraft expand the page as needed: Auto Size.
    Auto,
    /// Pre-defined size: a family and a size of it.
    Predefined,
    /// Custom size: a width and a height typed.
    Custom,
    /// Same as printer paper size.
    Paper,
    /// Size to fit drawing contents: `page.fit_to_drawing` on OK.
    Fit,
}

impl SizeOption {
    /// The word the window reports (`pageSetupSize`'s `choice`).
    const fn word(self) -> &'static str {
        match self {
            SizeOption::Auto => "auto",
            SizeOption::Predefined => "predefined",
            SizeOption::Custom => "custom",
            SizeOption::Paper => "paper",
            SizeOption::Fit => "fit",
        }
    }
}

/// The families of the Page Size tab's family box: each group of the size table, in the order the table lists them (`paper.rs` files the
/// DiaCraft-only sizes in them: Executive and Statement in Standard, A6 in Metric (ISO), 36 x 48 in in ANSI Architectural, and B4 and B5 in JIS).
fn size_families() -> Vec<&'static str> {
    let mut groups: Vec<&'static str> = Vec::new();
    for preset in SIZES {
        if !groups.contains(&preset.group) {
            groups.push(preset.group);
        }
    }
    groups
}

/// A family's name in `ui.elements`: its words in lower case, joined by `_` (`Metric (ISO)` is `metric_iso`).
fn family_slug(group: &str) -> String {
    group.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_ascii_lowercase).collect::<Vec<String>>().join("_")
}

/// The family and the size the family box and the size list hold on a page with no named size: A4 of Metric (ISO) on a metric page, Letter of
/// Standard on any other (ours).
fn opening_size(metric: bool) -> (&'static str, &'static str) {
    let id = if metric { "a4" } else { "letter" };
    size_preset(id).or_else(|| SIZES.first()).map_or(("Standard", "letter"), |s| (s.group, s.id))
}

/// The families of the family box: each `DrawingScaleType` of the scale table but that of no scale, in the order the table lists them.
fn scale_families() -> Vec<u8> {
    let mut kinds: Vec<u8> = Vec::new();
    for preset in SCALES {
        if preset.kind != 0 && !kinds.contains(&preset.kind) {
            kinds.push(preset.kind);
        }
    }
    kinds
}

/// The first scale of family `kind`: the one choosing the family puts in the scale box (census answer CM3).
fn first_scale(kind: u8) -> Option<&'static ScalePreset> {
    SCALES.iter().find(|s| s.kind == kind)
}

/// The family and the scale the boxes hold on a page with no listed scale: Metric's first scale, 1 : 1000, on every page (census answer:
/// a US page and a metric page alike, and a page with a custom scale), or the first family the table has.
fn opening_scale() -> (u8, &'static str) {
    first_scale(METRIC).or_else(|| SCALES.iter().find(|s| s.kind != 0)).map_or((METRIC, NO_SCALE), |s| (s.kind, s.id))
}

/// A length of a listed scale as the Custom scale boxes show it: its number and its unit's spelling. With `larger`, the length is shown in the largest
/// unit of its kind (inches to miles, or millimetres to kilometres) in which it is a whole number, so that 1000 mm reads 1 m (ours; the census read 1 : 1000
/// as 1 mm and 1 m).
fn scale_length((value, unit): (f64, Unit), larger: bool) -> (String, &'static str) {
    let inches = unit.to_internal(value);
    let (us, metric) = (UNITS.get(..4).unwrap_or(&[]), UNITS.get(4..).unwrap_or(&[]));
    let kind = if metric.iter().any(|u| u.eq_ignore_ascii_case(unit.code())) { metric } else { us };
    let whole = |n: f64| n >= 1.0 && (n - n.round()).abs() <= 1.0e-9 * n.max(1.0);
    let chosen = if larger {
        kind.iter().rev().copied().find(|u| length_unit(u).is_some_and(|l| whole(l.from_internal(inches)))).unwrap_or_else(|| spelling_of(unit))
    } else {
        spelling_of(unit)
    };
    (number_text(in_unit(inches, chosen)), chosen)
}

/// A family's name in the family box: the engine's word with a capital on each word ("Civil Engineering").
fn family_words(kind: u8) -> String {
    scale_family(kind)
        .split(' ')
        .map(|word| {
            let mut chars = word.chars();
            chars.next().map_or_else(String::new, |first| first.to_uppercase().collect::<String>() + chars.as_str())
        })
        .collect::<Vec<String>>()
        .join(" ")
}

/// What the dialog has typed and chosen, apart from the drawing until OK.
#[derive(Clone, Debug)]
struct Draft {
    name: String,
    /// The Page Size tab: the choice made, the family the family box shows (a group of the size table), the named size chosen, the typed width
    /// and height (Custom size) in `size_unit`, which is [`custom_unit`] of the units the draft measures in.
    size_option: SizeOption,
    size_family: &'static str,
    size_preset: &'static str,
    /// The person chose `size_preset` in the size box; else it is the size the tab opened on.
    size_chosen: bool,
    width: String,
    height: String,
    /// The unit `width` and `height` are read in: what the boxes show and a plain number typed in them is. It follows the units the draft measures
    /// in ([`Dialog::keep_size_unit`]), and the two texts are shown again in it, for the same size.
    size_unit: Unit,
    /// The page was measured in a metric unit when the dialog opened: it settles the unit of a page whose own units say nothing of paper.
    metric: bool,
    /// The way the page is held, and whether the person chose it in the dialog (a size typed on its own makes the page the way its sides say).
    orientation: Orientation,
    orientation_chosen: bool,
    /// The printer paper chosen (`None`: the page's own), and the way it is held.
    paper: Option<u32>,
    paper_way: Orientation,
    /// The Drawing Scale tab: the choice made, the family the family box shows (a `DrawingScaleType`) and the scale of it the scale box shows,
    /// and the custom scale's two lengths and their units.
    scale_option: ScaleOption,
    scale_family: u8,
    scale_preset: &'static str,
    scale_paper: String,
    scale_paper_unit: &'static str,
    scale_drawing: String,
    scale_drawing_unit: &'static str,
    /// The Page Properties tab: the Type chosen (a background page), and the background page the page is shown over (`None`: no background).
    background: bool,
    back_page: Option<u32>,
    /// The Measurement units chosen in the list (`None`: none chosen, so the page keeps its units or takes the scale's).
    units: Option<Unit>,
    /// The Drawing Scale tab's Page size (in measurement units) boxes as they show or are typed.
    real_width: String,
    real_height: String,
    /// The size on paper, in inches, that a length typed in those boxes gave, kept whole: the custom size's two boxes show it to six places, and OK sends
    /// these numbers while the boxes still show them (so that 7425 mm at 1 : 25 is 297 mm and not a hair less).
    exact: Option<(f64, f64)>,
}

/// The fitted page the Preview shows: the revision of the drawing and the drawing units to a paper inch it was read for, and the page's size (`None`: nothing to fit to).
type Fitted = ((u64, f64), Option<(f64, f64)>);

/// The Page Setup dialog while it is open.
pub struct Dialog {
    pub(crate) tab: DialogTab,
    /// The page the dialog works on: the one on view when it opened. For a page not made yet, the page whose setup the new page takes (`page.add`'s `like`).
    pub(crate) page: u32,
    /// The dialog is for a page not made yet: OK makes it.
    fresh: Option<Fresh>,
    base: PageSetup,
    print: Option<PrintSetup>,
    draft: Draft,
    /// The background pages the Page Properties tab lists for the page's Background: the drawing's, but for the page itself and those that have it for a background.
    backgrounds: Vec<(u32, String)>,
    /// Whether Type may be Background: a drawing keeps a page that is not a background, so the only such page may not be made one.
    can_be_background: bool,
    error: Option<String>,
    /// The tab whose lists have been scrolled to the choice they hold.
    scrolled_for: Option<DialogTab>,
    /// The Layout and Routing tab's draft, read from `page.routing` when the dialog opened (`None`: the engine did not answer).
    routing: Option<routing::Routing>,
    /// The Alt Text tab's draft, read from the page's alt text when the dialog opened (`alt_text.rs`).
    alt: alt_text::Alt,
    /// Whether the page has a shape to fit to (not a guide): Size to fit drawing contents is quiet otherwise.
    can_fit: bool,
    /// The page on paper that Size to fit drawing contents gives it, read for the revision of the drawing and the drawing units to a paper inch the draft held
    /// (`None` inside: nothing to fit to, or a fit the engine refuses), so that the Preview reads it each frame without measuring the drawing again.
    fitted: Option<Fitted>,
}

/// The Reorder Pages dialog while it is open.
pub struct Reorder {
    /// The page chosen in the list.
    pub(crate) selected: Option<u32>,
    /// Rename the pages with a default name for the places they take (`page.move`'s `renumber`).
    pub(crate) renumber: bool,
    error: Option<String>,
}

/// What the window remembers for page setup.
#[derive(Default)]
pub struct PageSetupState {
    /// `page.setup` of the page on view, for the revision and the page it was read for. `None` inside: the page has no setup to read.
    view: Option<((u64, u32), Option<PageSetup>)>,
    pub(crate) dialog: Option<Dialog>,
    pub(crate) reorder: Option<Reorder>,
}

/// A number the way a text box shows it: whole numbers without a fraction, no more than six places.
pub(crate) fn number_text(n: f64) -> String {
    let rounded = (n * 1.0e6).round() / 1.0e6;
    if rounded.fract() == 0.0 { format!("{}", rounded as i64) } else { format!("{rounded}") }
}

/// A typed number, if it is one: finite and above 0.
fn typed_length(text: &str) -> Option<f64> {
    text.trim().parse::<f64>().ok().filter(|n| n.is_finite() && *n > 0.0)
}

/// A length in inches as the Custom size boxes show it, in `unit`: the number to six places, with no unit (the unit is named beside the boxes).
fn size_text(inches: f64, unit: Unit) -> String {
    number_text(unit.from_internal(inches))
}

/// A length typed in a Custom size box, in inches: a plain number is in `unit`, and a length with a unit is taken in it (`10 in`, `25 cm`); `None` for text that
/// is no length, and for a length that is not above 0.
fn typed_size(text: &str, unit: Unit) -> Option<f64> {
    parse_length(text, unit).ok().filter(|inches| inches.is_finite() && *inches > 0.0)
}

/// The unit the Custom size boxes take and show for a page that measures in `measure`: the measurement unit when it is a unit of paper, inches,
/// millimetres, centimetres, points, picas, ciceros or didots, and otherwise inches for a unit of the US kind and millimetres for a metric one, since the boxes are lengths
/// on paper. Feet, yards and miles are the US kind, meters and kilometres the metric kind, and a unit that says nothing of paper (a unit of time) goes by `metric`, the
/// page as the dialog opened on it.
fn custom_unit(measure: Unit, metric: bool) -> Unit {
    match measure {
        Unit::Inch | Unit::InchFine | Unit::Millimetre | Unit::Centimetre | Unit::Point | Unit::Pica | Unit::Cicero | Unit::Didot => measure,
        Unit::Foot | Unit::Yard | Unit::Mile | Unit::MileFine | Unit::FeetInches => Unit::Inch,
        Unit::Metre | Unit::Kilometre => Unit::Millimetre,
        _ if metric => Unit::Millimetre,
        _ => Unit::Inch,
    }
}

/// What the Custom size boxes' unit is called in a refusal: `millimeters`, `inches`.
fn unit_noun(unit: Unit) -> &'static str {
    match unit {
        Unit::Millimetre => "millimeters",
        Unit::Centimetre => "centimeters",
        Unit::Point => "points",
        Unit::Pica => "picas",
        Unit::Cicero => "ciceros",
        Unit::Didot => "didots",
        _ => "inches",
    }
}

/// The unit's spelling in the dialog's lists for an engine unit code (`IN`, `FT`...); inches when the code is no length the engine takes.
fn unit_spelling(code: &str) -> &'static str {
    spelling_of(length_unit(code).unwrap_or(Unit::Inch))
}

/// The spelling of `unit` in the dialog's lists; inches for a unit they do not hold.
fn spelling_of(unit: Unit) -> &'static str {
    UNITS.iter().copied().find(|u| u.eq_ignore_ascii_case(unit.code())).unwrap_or("in")
}

/// The words the Measurement units list shows for `unit`: its entry's, or the unit's code for one that is not in the list (a page read from a file may hold another).
fn units_words(unit: Unit) -> &'static str {
    measure_unit(unit).map_or_else(|| unit.code(), |m| m.name)
}

/// The units the page's measurements show in, as the draft has them: those chosen in the list, else the ones the page will have after OK,
/// which are the drawing scale's when the draft changes the scale ([`Dialog::scale_unit`]) and the page's own otherwise.
fn draft_units(dialog: &Dialog) -> Unit {
    dialog.draft.units.unwrap_or_else(|| dialog.scale_unit())
}

/// A length stored in inches, as it shows in the unit `spelling`.
fn in_unit(inches: f64, spelling: &str) -> f64 {
    length_unit(spelling).unwrap_or(Unit::Inch).from_internal(inches)
}

impl Draft {
    /// While Pre-defined scale is chosen, the greyed Custom scale boxes show the scale chosen: its length on paper and its length in the drawing (1 mm and
    /// 1 m for 1 : 1000).
    fn show_preset_in_custom(&mut self) {
        if self.scale_option != ScaleOption::Predefined {
            return;
        }
        if let Some(preset) = SCALES.iter().find(|s| s.id == self.scale_preset) {
            (self.scale_paper, self.scale_paper_unit) = scale_length(preset.paper, false);
            (self.scale_drawing, self.scale_drawing_unit) = scale_length(preset.drawing, true);
        }
    }

    /// Makes the page `size` inches on paper, a custom size, as a length typed in the Page size (in measurement units) boxes asks: the page is held the
    /// way the size is, so that OK does not turn it back. The Custom size boxes show it in `unit`.
    fn set_typed_size(&mut self, size: (f64, f64), unit: Unit) {
        self.exact = Some(size);
        self.size_unit = unit;
        self.width = size_text(size.0, unit);
        self.height = size_text(size.1, unit);
        self.size_option = SizeOption::Custom;
        self.orientation = Orientation::of(size.0, size.1);
    }

    /// Whether the Custom size boxes show the exact size the draft holds, and that size in inches.
    fn exact_shown(&self) -> Option<(f64, f64)> {
        self.exact.filter(|(w, h)| self.width == size_text(*w, self.size_unit) && self.height == size_text(*h, self.size_unit))
    }

    /// Shows the Custom size boxes in `unit`, for the size they hold: what is typed in them is read in the unit they were in and shown in the new one. A text that is
    /// no length is left as it is, and the size is kept whole in inches while both boxes can be read, so that a unit chosen and chosen back loses no digit.
    fn show_size_in(&mut self, unit: Unit) {
        if unit == self.size_unit {
            return;
        }
        let was = self.size_unit;
        let held = self.exact_shown();
        let read = |text: &str, exact: Option<f64>| exact.or_else(|| typed_size(text, was));
        let (width, height) = (read(&self.width, held.map(|h| h.0)), read(&self.height, held.map(|h| h.1)));
        if let Some(inches) = width {
            self.width = size_text(inches, unit);
        }
        if let Some(inches) = height {
            self.height = size_text(inches, unit);
        }
        if let Some(both) = width.zip(height) {
            self.exact = Some(both);
        }
        self.size_unit = unit;
    }

    /// Whether the size box shows the size the draft holds: the size is of the family the family box shows.
    fn size_shown(&self) -> bool {
        SIZES.iter().any(|s| s.id == self.size_preset && s.group == self.size_family)
    }

    /// The custom size the two boxes ask for, in inches: the exact size a typed length gave (or the page's own) while the boxes still show it, else what they hold, read
    /// in the unit they are in: a plain number is that unit's, and a length with a unit is taken in it.
    fn custom_size(&self) -> Option<(f64, f64)> {
        self.exact_shown().or_else(|| typed_size(&self.width, self.size_unit).zip(typed_size(&self.height, self.size_unit)))
    }

    /// The draft of the page `base` says, on a page whose units are metric or not (`metric`).
    fn of(base: &PageSetup, metric: bool) -> Draft {
        let (paper_value, drawing_value) = (base.scale.paper, base.scale.drawing);
        let paper_unit = unit_spelling(&base.scale.paper_unit);
        let drawing_unit = unit_spelling(&base.scale.drawing_unit);
        // A page at a listed scale opens on its family and scale; a page with no scale, or a custom one, holds the family it would open on.
        let (opening_family, opening_preset) = opening_scale();
        let (scale_option, scale_family, scale_preset) = match base.scale.preset {
            Some(p) if p.kind == 0 => (ScaleOption::None, opening_family, opening_preset),
            Some(p) => (ScaleOption::Predefined, p.kind, p.id),
            None => (ScaleOption::Custom, opening_family, opening_preset),
        };
        // The Page Size tab opens on the family that holds the page's size, with that size chosen; on Custom size when none does; and on Auto Size
        // when the page grows by itself.
        let (size_family, size_preset) = base.size.map_or_else(|| opening_size(metric), |s| (s.group, s.id));
        // The Custom size boxes show the page in the unit its measurement units give them, and the page's own size is the exact one they show.
        let size_unit = custom_unit(base.units, metric);
        let size_option = if base.auto_size {
            SizeOption::Auto
        } else if base.size.is_some() {
            SizeOption::Predefined
        } else {
            SizeOption::Custom
        };
        Draft {
            name: base.name.clone(),
            size_option,
            size_family,
            size_preset,
            size_chosen: false,
            width: size_text(base.width, size_unit),
            height: size_text(base.height, size_unit),
            size_unit,
            metric,
            orientation: base.orientation,
            orientation_chosen: false,
            paper: None,
            paper_way: base.paper.orientation,
            scale_option,
            scale_family,
            scale_preset,
            scale_paper: number_text(in_unit(paper_value, paper_unit)),
            scale_paper_unit: paper_unit,
            scale_drawing: number_text(in_unit(drawing_value, drawing_unit)),
            scale_drawing_unit: drawing_unit,
            background: base.background,
            back_page: base.back_page,
            units: None,
            real_width: String::new(),
            real_height: String::new(),
            exact: Some((base.width, base.height)),
        }
    }
}

fn bad(msg: impl Into<String>) -> EngineError {
    EngineError::BadParams { cmd: "window.pageSetup".to_owned(), msg: msg.into() }
}

/// The commands that put page `id`, made like a page whose setup is now `now`, back to the setup `showed` that the dialog read when it opened: the drawing scale, the size
/// on paper, the printer paper, the measurement units and Auto Size, each only where `now` differs.
fn restore_commands(showed: &PageSetup, now: &PageSetup, id: u32, out: &mut Vec<(&'static str, Value)>) {
    let near = |a: f64, b: f64| (a - b).abs() <= 1.0e-9 * a.abs().max(b.abs()).max(1.0);
    let (was, is) = (&showed.scale, &now.scale);
    let scaled = !near(was.paper, is.paper)
        || !near(was.drawing, is.drawing)
        || was.kind != is.kind
        || was.paper_unit != is.paper_unit
        || was.drawing_unit != is.drawing_unit;
    // The scale first: it keeps the size on paper, so that the size after it is the one that stays.
    if scaled {
        let params = match was.preset {
            Some(preset) => json!({"preset": preset.id, "page": id}),
            None => {
                let (paper_unit, drawing_unit) = (unit_spelling(&was.paper_unit), unit_spelling(&was.drawing_unit));
                json!({
                    "paper": in_unit(was.paper, paper_unit), "paper_unit": paper_unit,
                    "drawing": in_unit(was.drawing, drawing_unit), "drawing_unit": drawing_unit, "page": id,
                })
            }
        };
        out.push(("page.scale", params));
    }
    if !near(showed.width, now.width) || !near(showed.height, now.height) {
        out.push(("page.size", json!({"width": showed.width, "height": showed.height, "page": id})));
    }
    if showed.paper.kind != now.paper.kind || showed.paper.orientation != now.paper.orientation {
        // A page that named no paper showed the stand-in: that paper is written, since a paper cannot be taken out.
        let kind = showed.paper.kind.or(showed.paper.known.map(|p| p.kind));
        let mut params = json!({"orientation": showed.paper.orientation.name(), "page": id});
        if let Some(kind) = kind
            && let Some(map) = params.as_object_mut()
        {
            map.insert("kind".to_owned(), json!(kind));
        }
        out.push(("page.paper", params));
    }
    if scaled || showed.units != now.units {
        out.push(("page.units", json!({"units": showed.units.code(), "page": id})));
    }
    if showed.auto_size != now.auto_size {
        out.push(("page.auto_size", json!({"on": showed.auto_size, "page": id})));
    }
}

impl Dialog {
    /// The `page.scale` OK sends for page `page`, if the draft changes the drawing scale: a custom scale typed (refused in words when a length is not a number), or another
    /// scale of the list.
    fn scale_change(&self, page: u32) -> std::result::Result<Option<Value>, String> {
        let (base, d) = (&self.base, &self.draft);
        let base_preset = base.scale.preset.map(|s| s.id);
        Ok(match d.scale_option {
            ScaleOption::Custom => {
                let (Some(paper), Some(drawing)) = (typed_length(&d.scale_paper), typed_length(&d.scale_drawing)) else {
                    return Err("A custom scale needs two lengths: numbers above 0.".to_owned());
                };
                let (was_paper, was_drawing) = (
                    number_text(in_unit(base.scale.paper, unit_spelling(&base.scale.paper_unit))),
                    number_text(in_unit(base.scale.drawing, unit_spelling(&base.scale.drawing_unit))),
                );
                let same = base_preset.is_none()
                    && was_paper == number_text(paper)
                    && was_drawing == number_text(drawing)
                    && unit_spelling(&base.scale.paper_unit) == d.scale_paper_unit
                    && unit_spelling(&base.scale.drawing_unit) == d.scale_drawing_unit;
                (!same).then(
                    || json!({"paper": paper, "paper_unit": d.scale_paper_unit, "drawing": drawing, "drawing_unit": d.scale_drawing_unit, "page": page}),
                )
            }
            ScaleOption::None => (base_preset != Some(NO_SCALE)).then(|| json!({"preset": NO_SCALE, "page": page})),
            ScaleOption::Predefined => (base_preset != Some(d.scale_preset)).then(|| json!({"preset": d.scale_preset, "page": page})),
        })
    }

    /// The unit the Custom size boxes take and show now: [`custom_unit`] of the units the draft measures in.
    fn custom_unit(&self) -> Unit {
        custom_unit(draft_units(self), self.draft.metric)
    }

    /// Shows the Custom size boxes in the unit the draft's measurement units give them, for the size they hold: called each frame the dialog is drawn, whatever the tab,
    /// so that a unit chosen on the Page Properties tab, or a scale chosen on the Drawing Scale tab, has moved them by the time the Page Size tab is looked at.
    fn keep_size_unit(&mut self) {
        let unit = self.custom_unit();
        self.draft.show_size_in(unit);
    }

    /// The units the page will have after OK when none is chosen in the list: the unit `page.scale` gives `DrawingScale` when the draft changes the scale (the custom
    /// scale's drawing unit, or the list scale's), and the page's own otherwise. A custom scale that is not a number yet changes nothing.
    fn scale_unit(&self) -> Unit {
        let d = &self.draft;
        // The engine writes an inch fractional on a page in fractional inches.
        let paper = diacraft_engine::lengths::page_unit(&self.base.scale.paper_unit);
        let form = |unit: Unit| diacraft_engine::lengths::scale_form(unit, self.base.units, paper);
        match self.scale_change(self.page) {
            Ok(Some(_)) if d.scale_option == ScaleOption::Custom => form(length_unit(d.scale_drawing_unit).unwrap_or(Unit::Inch)),
            Ok(Some(params)) => {
                let id = params.get("preset").and_then(Value::as_str);
                SCALES.iter().find(|s| Some(s.id) == id).map_or(self.base.units, |s| form(s.drawing.1))
            }
            _ => self.base.units,
        }
    }

    /// The commands OK sends: what the person changed, in an order that lets each one meet the page the one before left. A text that is not a number
    /// is a refusal with words.
    fn commands(&self) -> std::result::Result<Vec<(&'static str, Value)>, String> {
        let (base, d) = (&self.base, &self.draft);
        let page = self.page;
        let mut out: Vec<(&'static str, Value)> = Vec::new();
        let name = self.typed_name()?;
        if name != base.name {
            out.push(("page.rename", json!({"id": page, "name": name})));
        }
        // The Page Properties tab's Type and Background: the type first, as a page made a background may name a background of its own.
        if d.background != base.background {
            out.push(("page.type", json!({"type": if d.background { "background" } else { "foreground" }, "page": page})));
        }
        if d.back_page != base.back_page {
            out.push(("page.background", json!({"background": d.back_page, "page": page})));
        }
        self.setup_commands(page, &mut out)?;
        Ok(out)
    }

    /// The commands OK sends for a page not made yet: a `page.add` with the name, the Type and the setup of the page the dialog started from
    /// (`like`), then its background and what the other tabs changed, for page `id`, the one the `page.add` makes ([`next_page_id`]). `now` is that page's setup as
    /// OK is pressed: where a program changed it since the dialog opened, the new page is put back to the setup the dialog showed ([`restore_commands`]).
    fn new_page_commands(&self, id: u32, now: Option<&PageSetup>) -> std::result::Result<Vec<(&'static str, Value)>, String> {
        let name = self.typed_name()?;
        let mut out: Vec<(&'static str, Value)> = vec![("page.add", json!({"name": name, "like": self.page, "background": self.draft.background}))];
        if let Some(back) = self.draft.back_page {
            out.push(("page.background", json!({"background": back, "page": id})));
        }
        if let Some(now) = now {
            restore_commands(&self.base, now, id, &mut out);
        }
        self.setup_commands(id, &mut out)?;
        Ok(out)
    }

    /// The name in the Name box, without the spaces at its ends; a refusal in words when there is none.
    fn typed_name(&self) -> std::result::Result<&str, String> {
        let name = self.draft.name.trim();
        if name.is_empty() { Err("The page needs a name.".to_owned()) } else { Ok(name) }
    }

    /// What the Page Size, Drawing Scale, Print Setup, Layout and Routing and Alt Text tabs changed from the setup the dialog read, as commands for page `page`.
    fn setup_commands(&self, page: u32, out: &mut Vec<(&'static str, Value)>) -> std::result::Result<(), String> {
        let (base, d) = (&self.base, &self.draft);
        // The size, and the way the page is held once it has the size. Auto Size is one of the Page Size tab's choices: choosing it turns Auto Size
        // on and leaves the size, and a size chosen turns it off (ours).
        let mut held = base.orientation;
        match d.size_option {
            SizeOption::Auto if !base.auto_size => out.push(("page.auto_size", json!({"on": true, "page": page}))),
            // Fit to Drawing turns Auto Size off itself, and is sent after the scale (below).
            SizeOption::Auto | SizeOption::Fit => {}
            SizeOption::Predefined | SizeOption::Custom | SizeOption::Paper => {
                if base.auto_size {
                    out.push(("page.auto_size", json!({"on": false, "page": page})));
                }
                let custom = match d.size_option {
                    SizeOption::Custom => {
                        let Some(size) = d.custom_size() else {
                            return Err(format!(
                                "A custom size needs a width and a height: numbers above 0 in {}, or lengths with a unit (10 in).",
                                unit_noun(d.size_unit)
                            ));
                        };
                        Some(size)
                    }
                    SizeOption::Paper => Some(self.paper_sheet()),
                    _ => None,
                };
                match custom {
                    Some((w, h)) => {
                        if (w - base.width).abs() > 1.0e-6 || (h - base.height).abs() > 1.0e-6 {
                            out.push(("page.size", json!({"width": w, "height": h, "page": page})));
                            held = Orientation::of(w, h);
                        }
                    }
                    None if base.size.map(|s| s.id) != Some(d.size_preset) => {
                        // Choosing a family chooses no size, so a family other than the opening size's leaves the box blank and nothing chosen: the opening size is not sent.
                        if !d.size_chosen && !d.size_shown() {
                            return Err("Choose a size in the list: no size is chosen.".to_owned());
                        }
                        out.push(("page.size", json!({"preset": d.size_preset, "page": page})));
                    }
                    None => {}
                }
            }
        }
        if d.orientation_chosen && d.orientation != held && d.size_option != SizeOption::Fit {
            out.push(("page.orientation", json!({"orientation": d.orientation.name(), "page": page})));
        }
        // The drawing scale (No scale (1:1), the scale of the scale box, or the custom lengths; nothing when the page has that scale already), then the units chosen
        // `page.scale` gives the page the scale's unit, so the units the person chose are sent after it.
        if let Some(params) = self.scale_change(page)? {
            out.push(("page.scale", params));
        }
        if let Some(units) = d.units.filter(|u| *u != self.scale_unit()) {
            out.push(("page.units", json!({"units": units.code(), "page": page})));
        }
        // Size to fit drawing contents, once the page has the scale the draft chooses: the page is fitted at it.
        if d.size_option == SizeOption::Fit {
            out.push(("page.fit_to_drawing", json!({"page": page})));
        }
        // The printer paper, last: a named size sets the paper too, and a paper chosen by hand is the person's last word.
        let kind = d.paper.filter(|k| base.paper.kind != Some(*k) || base.paper.assumed);
        let way = (d.paper_way != base.paper.orientation).then_some(d.paper_way);
        if kind.is_some() || way.is_some() {
            let mut params = serde_json::Map::new();
            if let Some(kind) = kind {
                params.insert("kind".to_owned(), json!(kind));
            }
            if let Some(way) = way {
                params.insert("orientation".to_owned(), json!(way.name()));
            }
            params.insert("page".to_owned(), json!(page));
            out.push(("page.paper", Value::Object(params)));
        }
        // The Layout and Routing tab's: a `page.set_routing` and a `connector.line_jumps` with only what was changed.
        if let Some(routing) = &self.routing {
            out.extend(routing.commands(page)?);
        }
        // The Alt Text tab's: a `page.alt_text` with only the text that was changed.
        if let Some(params) = self.alt.command(page) {
            out.push(("page.alt_text", params));
        }
        Ok(())
    }

    /// One sheet of the paper the draft holds, the way the draft holds it, in inches: Same as printer paper size gives the page this size. The paper
    /// chosen on the Print Setup tab, or the page's own (Letter when it names none the table knows).
    fn paper_sheet(&self) -> (f64, f64) {
        let kind = self.draft.paper.or(self.base.paper.kind);
        let (short, long) = kind
            .and_then(paper)
            .map_or((self.base.paper.width.min(self.base.paper.height), self.base.paper.width.max(self.base.paper.height)), |p| (p.width, p.height));
        if self.draft.paper_way == Orientation::Landscape { (long, short) } else { (short, long) }
    }
}

impl DiacraftApp {
    /// Reads `page.setup` of the page on view if the drawing or the page has changed since it was read. Called before the ribbon is drawn.
    pub(crate) fn refresh_page_view(&mut self) {
        let Some(page) = self.current_page() else {
            self.ui.page_setup.view = None;
            return;
        };
        let key = (self.session.revision(), page);
        if self.ui.page_setup.view.as_ref().is_some_and(|(known, _)| *known == key) {
            return;
        }
        let setup = self.session.document().and_then(|doc| read_setup(doc, page).ok());
        self.ui.page_setup.view = Some((key, setup));
    }

    /// What the page on view says of its setup, as the last frame read it.
    pub fn page_view(&self) -> Option<&PageSetup> {
        self.ui.page_setup.view.as_ref().and_then(|(_, setup)| setup.as_ref())
    }

    /// Whether the page on view has Auto Size on.
    pub(crate) fn auto_size_on(&self) -> bool {
        self.page_view().is_some_and(|s| s.auto_size)
    }

    /// Whether the row `mark` of a menu stands for the state the page on view is in.
    pub(crate) fn mark_is_current(&self, mark: crate::ribbon::spec::Mark) -> bool {
        use crate::ribbon::spec::Mark;
        match mark {
            Mark::None => false,
            Mark::Orientation(word) => self.page_view().is_some_and(|s| s.orientation.name() == word),
            Mark::ConnectorStyle(_) | Mark::NoTheme | Mark::Embellishment(_) => self.design_mark_is_current(mark),
            // The case the letters of the selection show, and the bullet of its paragraphs: the row of the one they all have is marked.
            Mark::Case(word) => matches!(self.case_mix(), crate::format::Mix::One(case) if case.word() == word),
            Mark::Bullet(n) => matches!(self.bullet_mix(), crate::format::Mix::One(bullet) if bullet == n),
            // The setting the containers selected all have (`container_ui.rs`).
            Mark::ContainerResize(_) | Mark::ContainerHeading(_) | Mark::ContainerMargin(_) => self.container_mark_is_current(mark),
            // The orientation and the direction the structure of lanes has (`swimlane_ui.rs`).
            Mark::SwimlaneOrientation(_) | Mark::SwimlaneDirection(_) => self.swimlane_mark_is_current(mark),
            // The layout the page holds and the arrangement of the position selected (`org_ui.rs`).
            Mark::OrgLayout(_) | Mark::OrgArrangement(_) => self.org_mark_is_current(mark),
        }
    }

    /// Whether the Page Setup dialog is open, and on which tab.
    pub fn page_setup_tab(&self) -> Option<&'static str> {
        self.ui.page_setup.dialog.as_ref().map(|d| d.tab.name())
    }

    /// Whether the Reorder Pages dialog is open.
    pub fn reorder_pages_open(&self) -> bool {
        self.ui.page_setup.reorder.is_some()
    }

    /// Opens the Page Setup dialog on `tab`, for page `page` or the page on view. A dialog that is open changes tab (and keeps what was typed).
    pub(crate) fn open_page_setup(&mut self, tab: DialogTab, page: Option<u32>) -> Result<()> {
        if let Some(dialog) = self.ui.page_setup.dialog.as_mut()
            && dialog.fresh.is_none()
            && page.is_none_or(|p| p == dialog.page)
        {
            dialog.tab = tab;
            return Ok(());
        }
        let page = match page {
            Some(page) => page,
            None => self.current_page().ok_or_else(|| bad("no document open"))?,
        };
        let dialog = self.page_setup_for(tab, page, None)?;
        self.ui.page_setup.dialog = Some(dialog);
        Ok(())
    }

    /// Opens the Page Setup dialog on `tab` for a page **not made yet**, of the kind `kind`, that takes the setup of page `like` or of the page on view
    /// Nothing is made until OK. A dialog open for a new page of that kind changes tab (and keeps what was typed); any other is replaced.
    pub(crate) fn open_new_page_setup(&mut self, tab: DialogTab, like: Option<u32>, kind: NewPage) -> Result<()> {
        if let Some(dialog) = self.ui.page_setup.dialog.as_mut()
            && dialog.fresh.as_ref().is_some_and(|fresh| fresh.asked == kind)
            && like.is_none_or(|p| p == dialog.page)
        {
            dialog.tab = tab;
            return Ok(());
        }
        let like = match like {
            Some(page) => page,
            None => self.current_page().ok_or_else(|| bad("no document open"))?,
        };
        let dialog = self.page_setup_for(tab, like, Some(kind))?;
        self.ui.page_setup.dialog = Some(dialog);
        Ok(())
    }

    /// The dialog on `tab` for page `page`, or, with `new`, for a page not made yet that takes the setup of page `page`.
    fn page_setup_for(&mut self, tab: DialogTab, page: u32, new: Option<NewPage>) -> Result<Dialog> {
        let doc = self.session.document().ok_or_else(|| bad("no document open"))?;
        let base = read_setup(doc, page).map_err(|p| bad(format!("{p:?}")))?;
        let routing = routing::Routing::read(&mut self.session, page, &base.scale.paper_unit);
        let doc = self.session.document().ok_or_else(|| bad("no document open"))?;
        let print = PrintSetup::of(doc, page);
        // Whether the page is measured in a metric unit, as a drop sizes a master for it: the family box opens on Metric there.
        let mut draft = Draft::of(&base, Units::of_page(doc, page) == Units::Metric);
        let alt = alt_text::Alt::read(doc, page);
        // A page not made yet starts as the kind asked for, with the name the dialog gives that kind and no background of its own. The name
        // stays what the dialog offered here, whatever the Type is switched to.
        let fresh = new.map(|asked| Fresh { asked });
        if let Some(fresh) = &fresh {
            draft.background = fresh.asked == NewPage::Background;
            draft.name = match fresh.asked {
                NewPage::Background => background_name(doc),
                NewPage::Foreground => next_page_id(doc).map_or_else(|| "Page".to_owned(), |id| doc.default_page_name(id)),
            };
            draft.back_page = None;
        }
        // The pages the Background box lists: the background pages, but the page itself and those that would make a loop (a background that has this page for its own).
        // A page not made yet is none of them, and no page has it for a background.
        let listed = |p: &diacraft_engine::doc::Page| {
            p.background && (fresh.is_some() || (p.id != page && !doc.background_chain(p.id).iter().any(|farther| farther.id == page)))
        };
        let backgrounds: Vec<(u32, String)> =
            doc.pages.iter().filter(|p| listed(p)).take(MAX_BACKGROUNDS_LISTED).map(|p| (p.id, shown(&p.name, 40))).collect();
        // A new page leaves the drawing its pages that are not backgrounds, so it may be either.
        let can_be_background = fresh.is_some() || base.background || doc.pages.iter().any(|p| p.id != page && !p.background);
        // A page not made yet has no shapes; a page has something to fit to when one of its shapes is not a guide (the engine's rule, also leaves out the
        // shapes of hidden layers, and then answers in words that there is nothing to fit to).
        let can_fit =
            fresh.is_none() && doc.page(page).is_some_and(|p| p.shapes.iter().any(|s| !s.del && s.kind != diacraft_engine::doc::ShapeType::Guide));
        Ok(Dialog {
            tab,
            page,
            fresh,
            base,
            print,
            draft,
            backgrounds,
            can_be_background,
            error: None,
            scrolled_for: None,
            routing,
            alt,
            can_fit,
            fitted: None,
        })
    }

    /// What the window reports of the Page Setup dialog's draft while it is open (`null` otherwise): the page it works on (or takes the setup of), `new` (the kind of
    /// page it makes on OK, or `null` for a page that exists), the name, the Type, the background page chosen (`null` for None), the measurement units and, for a page
    /// not made yet, the quiet "Open page in new window" box (`false`).
    pub(crate) fn page_setup_draft_state(&self) -> Value {
        self.ui.page_setup.dialog.as_ref().map_or(Value::Null, |d| {
            json!({
                "page": d.page,
                "new": d.fresh.as_ref().map(|fresh| fresh.asked.word()),
                "name": d.draft.name,
                "type": if d.draft.background { "background" } else { "foreground" },
                "background": d.draft.back_page,
                "units": units_words(draft_units(d)),
                "newWindow": d.fresh.as_ref().map(|_| false),
            })
        })
    }

    /// Edit Alt Text for a page: the Title box of the dialog's Alt Text tab takes the keyboard.
    pub(crate) fn page_setup_focus_alt_title(&mut self) {
        if let Some(dialog) = self.ui.page_setup.dialog.as_mut() {
            dialog.alt.focus_title = true;
        }
    }

    /// Closes the Page Setup dialog without sending anything.
    pub(crate) fn close_page_setup(&mut self) {
        self.ui.page_setup.dialog = None;
    }

    /// Forgets the dialogs, what was read of the page and the row of tabs' pointer work: another drawing replaced the one they were about.
    pub(crate) fn forget_page_setup(&mut self) {
        self.ui.page_setup = PageSetupState::default();
        self.ui.text_dialog = None;
        self.ui.snap_dialog = None;
        self.ui.layers = Default::default();
        self.ui.shape_data.define = None;
        self.ui.shape_data.ask = None;
        self.ui.link_data = Default::default();
        self.ui.refresh = Default::default();
        self.close_add_data_set();
        self.close_delete_data_set();
        self.close_rename_data_graphic();
        self.close_delete_data_graphic();
        self.ui.zoom_dialog = None;
        self.ui.reports_dialog = None;
        self.forget_compare();
        self.ui.data.forget_dialogs();
        self.ui.offset_dialog = None;
        self.ui.fit_dialog = None;
        self.ui.colors_dialog = None;
        self.ui.theme_colours = None;
        self.ui.data_graphic_item = None;
        self.ui.data_graphic_edit = None;
        self.ui.palette = None;
        self.ui.relayout = Default::default();
        self.forget_find();
        self.ui.tabs = crate::page_tabs::TabsState::default();
    }

    /// Sends what the dialog changed (OK). On a refusal the dialog stays open and says why.
    fn apply_page_setup(&mut self) {
        let Some(dialog) = self.ui.page_setup.dialog.as_ref() else { return };
        // A page not made yet: the `ID` it will get is read now, from the drawing as it is when OK is pressed, and not when the dialog opened (a page added since would have it).
        let made = dialog.fresh.as_ref().map(|_| self.session.document().and_then(next_page_id));
        let now = made.as_ref().and_then(|_| self.session.document().and_then(|doc| read_setup(doc, dialog.page).ok()));
        let (page, commands) = match made {
            None => (dialog.page, dialog.commands()),
            Some(Some(id)) => (dialog.page, dialog.new_page_commands(id, now.as_ref())),
            Some(None) => (dialog.page, Err("The drawing has no page number left for a new page.".to_owned())),
        };
        let label = match made {
            None => "Page setup",
            Some(_) if dialog.draft.background => "Add background page",
            Some(_) => undo_label::NEW_PAGE,
        };
        let commands = match commands {
            Ok(commands) => commands,
            Err(words) => {
                if let Some(dialog) = self.ui.page_setup.dialog.as_mut() {
                    dialog.error = Some(words);
                }
                return;
            }
        };
        let refit = commands.iter().any(|(id, _)| matches!(*id, "page.size" | "page.orientation" | "page.fit_to_drawing"));
        // A routing command goes in the batch whatever else is sent: the dialog's one undo step is labelled Page setup (Add background page for a new background page, New Page for a new page that is not one).
        let routing = commands.iter().any(|(id, _)| matches!(*id, "page.set_routing" | "connector.line_jumps"));
        let result = match commands.as_slice() {
            [] => Ok(vec![]),
            [(id, params)] if !routing => self.execute(id, params).map(|answer| vec![answer]),
            many => {
                let steps: Vec<Value> = many.iter().map(|(id, params)| json!({"command": id, "params": params})).collect();
                self.execute("command.batch", &json!({"commands": steps, "label": label}))
                    .map(|answer| answer.get("results").and_then(Value::as_array).cloned().unwrap_or_default())
            }
        };
        match result {
            Ok(answers) => {
                // The page `page.add` made is the first step's answer.
                let answer = answers.first().cloned().unwrap_or(Value::Null);
                self.ui.page_setup.dialog = None;
                // A fit that found nothing to fit to (the shapes are on hidden layers) changed nothing of the size: the engine's words say why.
                if let Some(says) = answers.iter().find(|a| a["fitted"] == json!(false)).and_then(|a| a["says"].as_str()) {
                    self.set_notice(says);
                }
                if made.is_some() {
                    // The new page is shown, so that what is drawn next is drawn on it (as Background Page did when it made the page at once).
                    if let Some(id) = answer.get("id").cloned()
                        && let Err(e) = self.execute("page.select", &json!({ "id": id }))
                    {
                        self.set_notice(&e.to_string());
                    }
                } else if refit && self.ui.page == Some(page) {
                    self.fit_page_to_window();
                }
            }
            Err(e) => {
                if let Some(dialog) = self.ui.page_setup.dialog.as_mut() {
                    dialog.error = Some(e.to_string());
                }
            }
        }
    }

    /// Fits the page on view to the drawing area: after a size or an orientation chosen by hand, so that the whole page is in view.
    pub(crate) fn fit_page_to_window(&mut self) {
        self.fit(false);
    }

    /// The dialogs of page setup over the window: Page Setup and Reorder Pages.
    pub(crate) fn page_dialogs(&mut self, ctx: &Context, t: Tokens) {
        // Edit Header & Footer of the Print view draws nothing while it is closed.
        self.print_header_footer_dialog(ctx, t);
        if self.ui.page_setup.dialog.is_some() {
            self.page_setup_dialog(ctx, t);
        }
        if self.ui.page_setup.reorder.is_some() {
            self.reorder_dialog(ctx, t);
        }
        if self.ui.text_dialog.is_some() {
            self.text_dialog(ctx, t);
        }
        if self.ui.snap_dialog.is_some() {
            self.snap_dialog(ctx, t);
        }
        if self.ui.zoom_dialog.is_some() {
            self.zoom_dialog(ctx, t);
        }
        if self.web_page_card_open() {
            self.web_page_card(ctx, t);
        }
        if self.ui.reports_dialog.is_some() {
            self.reports_dialog(ctx, t);
        }
        if self.ui.compare.dialog.is_some() {
            self.compare_dialog(ctx, t);
        }
        // Refresh Data and Configure Refresh are drawn before the Data Selector, which Change Data Source opens over Configure Refresh.
        self.refresh_dialogs(ctx, t);
        if self.ui.data.is_open() {
            self.quick_import_dialog(ctx, t);
            self.data_selector_dialog(ctx, t);
        }
        if self.ui.panes.issues.box_open() {
            self.no_issues_box(ctx, t);
        }
        if self.ui.ruler_grid.is_some() {
            self.ruler_grid_dialog(ctx, t);
        }
        if self.ui.offset_dialog.is_some() {
            self.offset_dialog(ctx, t);
        }
        if self.ui.fit_dialog.is_some() {
            self.fit_curve_dialog(ctx, t);
        }
        // Before the Colors dialog, which opens over it for one of its colours and takes the keys first.
        if self.ui.theme_colours.is_some() {
            self.theme_colours_dialog(ctx, t);
        }
        // Under Edit Item, which opens over it and takes the keys first.
        if self.ui.data_graphic_edit.is_some() {
            self.data_graphic_edit_dialog(ctx, t);
        }
        if self.ui.data_graphic_item.is_some() {
            self.data_graphic_item_dialog(ctx, t);
        }
        if self.ui.colors_dialog.is_some() {
            self.colors_dialog(ctx, t);
        }
        self.relayout_dialogs(ctx, t);
        self.layers_dialogs(ctx, t);
        self.shape_data_dialogs(ctx, t);
        self.link_data_dialogs(ctx, t);
        self.external_data_dialogs(ctx, t);
        // Not a modal: it floats over the drawing area and the window under it takes the pointer and the keys (`find_dialog.rs`).
        if self.ui.find.dialog.is_some() {
            self.find_dialog_window(ctx, t);
        }
        if self.ui.options_dialog.is_some() {
            self.options_dialog(ctx, t);
        }
        if self.ui.select_by_type.is_some() {
            self.select_by_type_dialog(ctx, t);
        }
        if self.ui.protection.is_some() {
            self.protection_dialog(ctx, t);
        }
        if self.ui.callout_fields.is_some() {
            self.callout_fields_dialog(ctx, t);
        }
        if self.ui.schedule_dialog.is_some() {
            self.schedule_dialog(ctx, t);
        }
        if self.ui.repeat_plants.is_some() {
            self.repeat_plants_dialog(ctx, t);
        }
        if self.ui.org_arrange.is_some() {
            self.org_arrange_dialog(ctx, t);
        }
        self.insert_dialogs(ctx, t);
        // The cards of the ShapeSheet window: Insert Section and Edit Formula (`sheet/cards.rs`).
        self.sheet_cards(ctx, t);
        if self.ui.licenses.is_some() {
            self.licenses_window(ctx, t);
        }
    }

    /// The dialogs of the Insert tab over the window: Hyperlinks, ScreenTip, Field and Symbol (one function, so that `page_dialogs` stays within the lint's complexity).
    fn insert_dialogs(&mut self, ctx: &Context, t: Tokens) {
        if self.ui.insert.links.is_some() {
            self.links_dialog(ctx, t);
        }
        if self.ui.insert.screen_tip.is_some() {
            self.screen_tip_dialog(ctx, t);
        }
        if self.ui.insert.field.is_some() {
            self.field_dialog(ctx, t);
        }
        if self.ui.insert.symbol.is_some() {
            self.symbol_dialog(ctx, t);
        }
    }

    fn page_setup_dialog(&mut self, ctx: &Context, t: Tokens) {
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(280.0, 580.0);
        let content_h = (screen.height() - 200.0).clamp(110.0, 380.0);
        // Enter is OK, but not while a box has the keyboard: there Enter ends the typing.
        let typing = ctx.text_edit_focused();
        let Some(mut dialog) = self.ui.page_setup.dialog.take() else { return };
        dialog.keep_size_unit();
        // Size to fit drawing contents: the fitted page the Preview shows, read again only when the drawing or the draft's scale changes.
        if dialog.draft.size_option == SizeOption::Fit {
            let k = preview::units_per_inch(&dialog);
            let read_for = (self.session.revision(), k);
            if dialog.fitted.is_none_or(|(known, _)| known != read_for) {
                let size = self
                    .session
                    .document()
                    .and_then(|doc| diacraft_engine::draw::plan_fit(doc, dialog.page, Some(k)).ok().flatten())
                    .map(|plan| (plan.width, plan.height));
                dialog.fitted = Some((read_for, size));
            }
        }
        // While the Spacing dialog is open over this one it takes the keys, and so does a list that is open: Escape closes it, in the frame it is pressed, before the dialog could see
        // it, so whether one was open is asked first.
        let spacing_open = dialog.routing.as_ref().is_some_and(|r| r.dialog.is_some());
        let list_open = egui::Popup::is_any_open(ctx);
        let mut ok = false;
        let mut cancel = false;
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = egui::Modal::new(Id::unique("page_setup_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new("Page Setup").font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(6.0);
            tab_strip(ui, &t, &mut dialog, &mut seen);
            ui.add_space(6.0);
            // **The content is as tall for every tab**, and so is each list in it: a dialog that changes its size as its parts find theirs takes
            // several frames to settle in the middle of the window (and a scroll area left to shrink stays as small as it first saw its rows).
            let list_h = (content_h * 0.5).clamp(70.0, 190.0);
            let content = egui::ScrollArea::vertical()
                .id_salt("page_setup_content")
                .min_scrolled_height(content_h)
                .max_height(content_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width(width - 14.0);
                    match dialog.tab {
                        // The three tabs with the Preview: it sits at the right of their controls, or under them in a narrow dialog.
                        DialogTab::PrintSetup => preview::beside(ui, &t, &mut dialog, &mut seen, |ui, d, seen| print_tab(ui, &t, d, list_h, seen)),
                        DialogTab::PageSize => preview::beside(ui, &t, &mut dialog, &mut seen, |ui, d, seen| size_tab(ui, &t, d, seen)),
                        DialogTab::DrawingScale => preview::beside(ui, &t, &mut dialog, &mut seen, |ui, d, seen| scale_tab(ui, &t, d, seen)),
                        DialogTab::PageProperties => properties_tab(ui, &t, &mut dialog, &mut seen),
                        DialogTab::LayoutAndRouting => routing::tab(ui, &t, &mut dialog, &mut seen),
                        DialogTab::AltText => alt_text::tab(ui, &t, &mut dialog, &mut seen),
                    }
                });
            seen.push(("pagesetup.content".to_owned(), content.inner_rect, true));
            ui.add_space(6.0);
            if let Some(error) = &dialog.error {
                ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                ui.add_space(4.0);
            }
            ui.horizontal(|ui| {
                crate::widgets::dialog_help(ui, "page_setup", Some(dialog.tab.name()));
                for (label, key, primary) in [("OK", "pagesetup.ok", true), ("Cancel", "pagesetup.cancel", false)] {
                    let button = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(egui::vec2(84.0, 26.0)));
                    seen.push((key.to_owned(), button.rect, true));
                    if button.clicked() {
                        if primary { ok = true } else { cancel = true }
                    }
                }
            });
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if !list_open && !spacing_open {
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
                cancel = true;
            }
            if !typing && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
                ok = true;
            }
        }
        self.ui.page_setup.dialog = Some(dialog);
        if cancel {
            self.close_page_setup();
        } else if ok {
            self.apply_page_setup();
        }
        // The Spacing dialog is drawn last, so that it is the one on top.
        self.routing_spacing_dialog(ctx, t);
    }

    /// What the window reports of the Layout and Routing tab's draft, its Spacing dialog and its preview while the Page Setup dialog is open; `null` otherwise.
    pub(crate) fn page_setup_routing_state(&self) -> Value {
        self.ui.page_setup.dialog.as_ref().and_then(|d| d.routing.as_ref()).map_or(Value::Null, routing::Routing::state_json)
    }

    /// What the window reports of the Drawing Scale tab's draft while the Page Setup dialog is open (`null` otherwise): the choice made, the family
    /// and the scale the two boxes show, and the custom scale's boxes as typed.
    pub(crate) fn page_setup_scale_state(&self) -> Value {
        self.ui.page_setup.dialog.as_ref().map_or(Value::Null, |dialog| {
            let d = &dialog.draft;
            json!({
                "choice": d.scale_option.word(),
                "family": scale_family(d.scale_family),
                "preset": d.scale_preset,
                "custom": {"paper": d.scale_paper, "paper_unit": d.scale_paper_unit, "drawing": d.scale_drawing, "drawing_unit": d.scale_drawing_unit},
                "pageSize": {"width": d.real_width, "height": d.real_height, "unit": draft_units(dialog).code()},
            })
        })
    }

    /// What the window reports of the Page Size tab's draft while the Page Setup dialog is open (`null` otherwise): the choice made, the family the
    /// family box shows and the size chosen, the custom size as typed, and the way the page is held.
    pub(crate) fn page_setup_size_state(&self) -> Value {
        self.ui.page_setup.dialog.as_ref().map_or(Value::Null, |dialog| {
            let d = &dialog.draft;
            json!({
                "choice": d.size_option.word(),
                "family": d.size_family,
                "preset": d.size_preset,
                "custom": {"width": d.width, "height": d.height},
                "unit": short_name(d.size_unit),
                "orientation": d.orientation.name(),
            })
        })
    }

    /// What the window reports of the Preview while the Page Setup dialog is open (`null` otherwise; `page_setup/preview.rs`).
    pub(crate) fn page_setup_preview_state(&self) -> Value {
        self.ui.page_setup.dialog.as_ref().map_or(Value::Null, preview::state_json)
    }
}

/// The row of tabs.
fn tab_strip(ui: &mut Ui, t: &Tokens, dialog: &mut Dialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.horizontal_wrapped(|ui| {
        for tab in DialogTab::ALL {
            let selected = dialog.tab == tab;
            let button = ui.add(egui::Button::selectable(selected, RichText::new(tab.name()).font(theme::font(size::LABEL)).color(t.text)));
            seen.push((format!("pagesetup.tab.{}", tab.name()), button.rect, true));
            if button.clicked() {
                dialog.tab = tab;
            }
        }
    });
}

fn heading(ui: &mut Ui, t: &Tokens, words: &str) {
    let response = ui.label(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, words));
}

/// What a list box tells a screen reader: its name and the choice it shows.
fn combo_info(enabled: bool, name: &str, choice: &str) -> egui::WidgetInfo {
    egui::WidgetInfo { current_text_value: Some(choice.to_owned()), ..egui::WidgetInfo::labeled(egui::Role::ComboBox, enabled, name) }
}

fn label(ui: &mut Ui, t: &Tokens, words: impl Into<String>) {
    ui.label(RichText::new(words.into()).font(theme::font(size::LABEL)).color(t.text));
}

/// A small box for a typed number.
fn field(ui: &mut Ui, text: &mut String, id: &str, enabled: bool, seen: &mut Vec<(String, egui::Rect, bool)>) -> egui::Response {
    let response =
        ui.add_enabled(enabled, egui::TextEdit::singleline(text).desired_width(64.0).char_limit(FIELD_CHARS).font(theme::font(size::LABEL)));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, enabled, id));
    seen.push((id.to_owned(), response.rect, enabled));
    response
}

/// The two radio buttons of a way the page or the paper is held.
fn orientation_choice(ui: &mut Ui, t: &Tokens, way: &mut Orientation, prefix: &str, seen: &mut Vec<(String, egui::Rect, bool)>) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        for (choice, words) in [(Orientation::Portrait, "Portrait"), (Orientation::Landscape, "Landscape")] {
            let r = ui.radio(*way == choice, RichText::new(words).font(theme::font(size::LABEL)).color(t.text));
            seen.push((format!("{prefix}.{}", choice.name()), r.rect, true));
            if r.clicked() && *way != choice {
                *way = choice;
                changed = true;
            }
        }
    });
    changed
}

/// A size on paper as the census's lists write it: inches, or millimetres for a metric group, with the unit on each length.
fn size_words(width: f64, height: f64, metric: bool) -> String {
    if metric {
        format!("{} mm x {} mm", number_text((width * 25.4).round()), number_text((height * 25.4).round()))
    } else {
        format!("{} in x {} in", number_text(width), number_text(height))
    }
}

/// A list row that fills the list's width and keeps its text at the left: the row of the choice made is marked.
fn list_row(ui: &mut Ui, t: &Tokens, selected: bool, words: &str) -> egui::Response {
    let row = egui::Button::selectable(selected, RichText::new(words).font(theme::font(size::LABEL)).color(t.text))
        .min_size(egui::vec2(ui.available_width(), 22.0));
    ui.add(row)
}

/// A box that shows a number the page's cells hold and takes none: the engine has no command that writes it.
fn quiet_box(ui: &mut Ui, text: &str, words: &str) -> egui::Response {
    let mut shown = text.to_owned();
    let response = ui.add(egui::TextEdit::singleline(&mut shown).desired_width(44.0).font(theme::font(size::LABEL)));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, false, words));
    response
}

fn print_tab(ui: &mut Ui, t: &Tokens, dialog: &mut Dialog, list_h: f32, seen: &mut Vec<(String, egui::Rect, bool)>) {
    heading(ui, t, "Printer paper");
    let scroll_now = dialog.scrolled_for != Some(DialogTab::PrintSetup);
    let current = dialog.draft.paper.or(if dialog.base.paper.assumed { None } else { dialog.base.paper.kind });
    let list_h = (list_h * 0.8).max(60.0);
    let list =
        egui::ScrollArea::vertical().id_salt("page_setup_papers").min_scrolled_height(list_h).max_height(list_h).auto_shrink([false, false]).show(
            ui,
            |ui| {
                ui.with_layout(egui::Layout::top_down_justified(egui::Align::LEFT), |ui| {
                    for paper in PAPERS {
                        let selected = current == Some(paper.kind);
                        let metric = paper.name.starts_with('A') || paper.name.contains("JIS");
                        let words = format!("{}   {}", paper.name, size_words(paper.width, paper.height, metric));
                        let r = list_row(ui, t, selected, &words);
                        seen.push((format!("pagesetup.paper.{}", paper.kind), r.rect, true));
                        if selected && scroll_now {
                            r.scroll_to_me(Some(egui::Align::Center));
                        }
                        if r.clicked() {
                            dialog.draft.paper = Some(paper.kind);
                        }
                    }
                });
            },
        );
    seen.push(("pagesetup.paper.list".to_owned(), list.inner_rect, true));
    if dialog.base.paper.assumed && dialog.draft.paper.is_none() {
        ui.label(RichText::new("This page names no paper, so Letter is assumed.").font(theme::font(size::LABEL)).color(t.text_dim));
    }
    dialog.scrolled_for = Some(DialogTab::PrintSetup);
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        label(ui, t, "Paper is held");
        orientation_choice(ui, t, &mut dialog.draft.paper_way, "pagesetup.paper_orientation", seen);
    });
    ui.add_space(4.0);
    // What the page's cells say about printing, drawn quiet: the engine has no command that writes them yet.
    heading(ui, t, "Print zoom, margins and centring: the page's own cells, which no command changes yet");
    let print = dialog.print;
    ui.add_enabled_ui(false, |ui| {
        ui.horizontal_wrapped(|ui| {
            let r = ui.radio(print.is_some_and(|p| !p.fit), "Adjust to");
            seen.push(("pagesetup.print.zoom".to_owned(), r.rect, false));
            quiet_box(ui, &number_text(print.map_or(100.0, |p| p.scale_x * 100.0)), "Print zoom in percent");
            ui.label("% of normal size");
        });
        ui.horizontal_wrapped(|ui| {
            let r = ui.radio(print.is_some_and(|p| p.fit), "Fit to");
            seen.push(("pagesetup.print.fit".to_owned(), r.rect, false));
            quiet_box(ui, &print.map_or(1, |p| p.pages_x).to_string(), "Sheets across");
            ui.label("sheets across by");
            quiet_box(ui, &print.map_or(1, |p| p.pages_y).to_string(), "Sheets down");
            ui.label("down");
        });
        let (left, right, top, bottom) = print.map_or((0.25, 0.25, 0.25, 0.25), |p| (p.left, p.right, p.top, p.bottom));
        let margins = ui.horizontal_wrapped(|ui| {
            ui.label("Margins in inches: left");
            quiet_box(ui, &number_text(left), "Left margin");
            ui.label("right");
            quiet_box(ui, &number_text(right), "Right margin");
            ui.label("top");
            quiet_box(ui, &number_text(top), "Top margin");
            ui.label("bottom");
            quiet_box(ui, &number_text(bottom), "Bottom margin");
        });
        seen.push(("pagesetup.print.margins".to_owned(), margins.response.rect, false));
        ui.horizontal_wrapped(|ui| {
            for (name, words, on) in [
                ("centre_x", "Center horizontally", print.is_some_and(|p| p.centre_x)),
                ("centre_y", "Center vertically", print.is_some_and(|p| p.centre_y)),
                ("grid", "Print grid lines", print.is_some_and(|p| p.print_grid)),
            ] {
                let mut on = on;
                let r = ui.checkbox(&mut on, words);
                seen.push((format!("pagesetup.print.{name}"), r.rect, false));
            }
        });
    });
}

/// The Page Size tab: Let DiaCraft expand the page as needed, Pre-defined size with a family
/// box over a size box of that family's sizes (two boxes, as the Drawing Scale tab has, so that the tab fits the dialog), Custom size with its two boxes, Same as printer paper size and Size to fit drawing contents
/// (quiet on a page with no shape to fit to), one under the other; then the page's orientation.
fn size_tab(ui: &mut Ui, t: &Tokens, dialog: &mut Dialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let can_fit = dialog.can_fit;
    let d = &mut dialog.draft;
    size_choice(ui, t, d, SizeOption::Auto, ("Let DiaCraft expand the page as needed", "pagesetup.size.auto"), seen);
    size_choice(ui, t, d, SizeOption::Predefined, ("Pre-defined size", "pagesetup.size.predefined"), seen);
    let predefined = d.size_option == SizeOption::Predefined;
    ui.horizontal(|ui| {
        ui.add_space(SCALE_INDENT);
        ui.vertical(|ui| {
            size_family_box(ui, d, predefined, seen);
            ui.add_space(2.0);
            size_box(ui, d, predefined, seen);
        });
    });
    ui.add_space(4.0);
    size_choice(ui, t, d, SizeOption::Custom, ("Custom size", "pagesetup.size.custom"), seen);
    ui.horizontal(|ui| {
        ui.add_space(SCALE_INDENT);
        ui.horizontal_wrapped(|ui| {
            label(ui, t, "Width");
            if field(ui, &mut d.width, "pagesetup.size.width", true, seen).changed() {
                d.size_option = SizeOption::Custom;
            }
            label(ui, t, "Height");
            if field(ui, &mut d.height, "pagesetup.size.height", true, seen).changed() {
                d.size_option = SizeOption::Custom;
            }
            label(ui, t, short_name(d.size_unit));
        });
    });
    ui.add_space(4.0);
    size_choice(ui, t, d, SizeOption::Paper, ("Same as printer paper size", "pagesetup.size.same_as_paper"), seen);
    if can_fit {
        size_choice(ui, t, d, SizeOption::Fit, ("Size to fit drawing contents", "pagesetup.size.fit"), seen);
    } else {
        quiet_choice(
            ui,
            t,
            d.size_option == SizeOption::Fit,
            ("Size to fit drawing contents", "pagesetup.size.fit"),
            "The page has no shapes to fit it to.",
            seen,
        );
    }
    ui.add_space(6.0);
    heading(ui, t, "Page orientation");
    if orientation_choice(ui, t, &mut dialog.draft.orientation, "pagesetup.orientation", seen) {
        // The page turns with the sizes typed: the width and the height change places.
        std::mem::swap(&mut dialog.draft.width, &mut dialog.draft.height);
        dialog.draft.exact = dialog.draft.exact.map(|(w, h)| (h, w));
        dialog.draft.orientation_chosen = true;
    }
}

/// One of the Page Size tab's choices: a radio button named `name` with `words`.
fn size_choice(ui: &mut Ui, t: &Tokens, d: &mut Draft, option: SizeOption, (words, name): (&str, &str), seen: &mut Vec<(String, egui::Rect, bool)>) {
    let r = ui.radio(d.size_option == option, RichText::new(words).font(theme::font(size::LABEL)).color(t.text));
    seen.push((name.to_owned(), r.rect, true));
    if r.clicked() {
        d.size_option = option;
    }
    ui.add_space(2.0);
}

/// A choice drawn quiet, with the words `why` on hover.
fn quiet_choice(ui: &mut Ui, t: &Tokens, chosen: bool, (words, name): (&str, &str), why: &str, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let r = ui.add_enabled(false, egui::RadioButton::new(chosen, RichText::new(words).font(theme::font(size::LABEL)).color(t.text_disabled)));
    seen.push((name.to_owned(), r.rect, false));
    r.disabled_screen_tip(why);
    ui.add_space(2.0);
}

/// The Page Size tab's family box: the groups of the size table, in its order. Choosing a family fills the size box and chooses no size.
fn size_family_box(ui: &mut Ui, d: &mut Draft, enabled: bool, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let shown = d.size_family;
    let combo = ui.add_enabled_ui(enabled, |ui| {
        egui::ComboBox::from_id_salt("pagesetup.size.family")
            .width(SCALE_BOX_W)
            .height(SCALE_LIST_H)
            .selected_text(RichText::new(shown).font(theme::font(size::LABEL)))
            .show_ui(ui, |ui| {
                for group in size_families() {
                    let item = ui.selectable_label(shown == group, RichText::new(group).font(theme::font(size::LABEL)));
                    seen.push((format!("pagesetup.size.family.{}", family_slug(group)), item.rect, true));
                    if item.clicked() {
                        // Choosing another family chooses no size: whatever the family before had chosen is left behind (CodeRabbit p2-13 #2).
                        if group != d.size_family {
                            d.size_chosen = false;
                        }
                        d.size_family = group;
                    }
                }
            })
    });
    let response = combo.inner.response;
    response.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(egui::Role::ComboBox, enabled, "Page size family");
        info.current_text_value = Some(shown.to_owned());
        info
    });
    seen.push(("pagesetup.size.family".to_owned(), response.rect, enabled));
}

/// A named size as the size box writes it (the name, a colon and two spaces, then the size with a unit on each length; an architectural size
/// alone), width first while the page is upright and height first while it is on its side.
fn size_entry(preset: &SizePreset, landscape: bool) -> String {
    let metric = preset.group == "Metric (ISO)" || preset.group == "JIS";
    let (width, height) = if landscape { (preset.height, preset.width) } else { (preset.width, preset.height) };
    if preset.group == "ANSI Architectural" {
        // An architectural entry is its size alone: the family has no names in the census's list.
        size_words(width, height, metric)
    } else {
        format!("{}:  {}", preset.name, size_words(width, height, metric))
    }
}

/// The Page Size tab's size box: the sizes of the family the family box shows, in the table's order. Choosing one sets the draft's size. While the
/// draft's size is of another family the box shows no size. Its rows are `pagesetup.size.<id>` while it is open. Greyed unless Pre-defined size is
/// chosen.
fn size_box(ui: &mut Ui, d: &mut Draft, enabled: bool, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let (landscape, family, before) = (d.orientation == Orientation::Landscape, d.size_family, d.size_preset);
    let shown = SIZES.iter().find(|s| s.id == before && s.group == family).map_or_else(String::new, |s| size_entry(s, landscape));
    let combo = ui.add_enabled_ui(enabled, |ui| {
        egui::ComboBox::from_id_salt("pagesetup.size.preset")
            .width(SCALE_BOX_W)
            .height(SCALE_LIST_H)
            .selected_text(RichText::new(shown.as_str()).font(theme::font(size::LABEL)))
            .show_ui(ui, |ui| {
                for preset in SIZES.iter().filter(|s| s.group == family) {
                    let item = ui.selectable_label(before == preset.id, RichText::new(size_entry(preset, landscape)).font(theme::font(size::LABEL)));
                    seen.push((format!("pagesetup.size.{}", preset.id), item.rect, true));
                    if item.clicked() {
                        d.size_preset = preset.id;
                        d.size_chosen = true;
                    }
                }
            })
    });
    let response = combo.inner.response;
    response.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(egui::Role::ComboBox, enabled, "Pre-defined page size");
        info.current_text_value = Some(shown.clone());
        info
    });
    seen.push(("pagesetup.size.preset".to_owned(), response.rect, enabled));
}

/// The Drawing Scale tab: No scale (1:1), Pre-defined scale with a family box over a scale
/// box, Custom scale with its two lengths and their units, one under the other. The boxes of a choice that is not made are greyed.
fn scale_tab(ui: &mut Ui, t: &Tokens, dialog: &mut Dialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let d = &mut dialog.draft;
    let none_words = SCALES.iter().find(|s| s.id == NO_SCALE).map_or("No scale (1:1)", |s| s.name);
    for (option, words, name) in
        [(ScaleOption::None, none_words, "pagesetup.scale.none"), (ScaleOption::Predefined, "Pre-defined scale", "pagesetup.scale.predefined")]
    {
        let r = ui.radio(d.scale_option == option, RichText::new(words).font(theme::font(size::LABEL)).color(t.text));
        seen.push((name.to_owned(), r.rect, true));
        if r.clicked() {
            d.scale_option = option;
        }
        ui.add_space(2.0);
    }
    let predefined = d.scale_option == ScaleOption::Predefined;
    ui.horizontal(|ui| {
        ui.add_space(SCALE_INDENT);
        ui.vertical(|ui| {
            family_box(ui, d, predefined, seen);
            ui.add_space(2.0);
            scale_box(ui, d, predefined, seen);
        });
    });
    ui.add_space(4.0);
    let r = ui.radio(d.scale_option == ScaleOption::Custom, RichText::new("Custom scale").font(theme::font(size::LABEL)).color(t.text));
    seen.push(("pagesetup.scale.custom".to_owned(), r.rect, true));
    if r.clicked() {
        d.scale_option = ScaleOption::Custom;
    }
    d.show_preset_in_custom();
    let custom = d.scale_option == ScaleOption::Custom;
    let words = if custom { t.text } else { t.text_disabled };
    // (A row that wraps in a narrow window keeps its second line under the first, indented.)
    ui.horizontal(|ui| {
        ui.add_space(SCALE_INDENT);
        ui.horizontal_wrapped(|ui| {
            field(ui, &mut d.scale_paper, "pagesetup.scale.paper", custom, seen);
            unit_choice(ui, &mut d.scale_paper_unit, "pagesetup.scale.paper_unit", custom, seen);
            ui.label(RichText::new("on paper =").font(theme::font(size::LABEL)).color(words));
            field(ui, &mut d.scale_drawing, "pagesetup.scale.drawing", custom, seen);
            unit_choice(ui, &mut d.scale_drawing_unit, "pagesetup.scale.drawing_unit", custom, seen);
            ui.label(RichText::new("in the drawing").font(theme::font(size::LABEL)).color(words));
        });
    });
    ui.add_space(8.0);
    real_size_group(ui, t, dialog, seen);
    ui.add_space(6.0);
    ui.add(
        egui::Label::new(
            RichText::new("A new scale keeps the page's size on paper. The shapes stay as they are.")
                .font(theme::font(size::LABEL))
                .color(t.text_dim),
        )
        .wrap(),
    );
}

/// The Drawing Scale tab's **Page size (in measurement units)** group: the page's size in the
/// drawing, a width box and a height box in the units the page will measure in after OK. Typing a length makes the page that length at the draft's scale
/// on paper, a custom size (144 ft by 96 ft at 1/4" = 1' 0" is a page of 36 by 24 inches); a scale or a size chosen on the other tabs shows here at
/// once. A box keeps what is typed while it has the keyboard, and shows the page's size again once it is left, so a length it cannot read goes back (ours).
fn real_size_group(ui: &mut Ui, t: &Tokens, dialog: &mut Dialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let outcome = preview::Outcome::of(dialog);
    let k = preview::units_per_inch(dialog);
    let unit = draft_units(dialog);
    let custom = dialog.custom_unit();
    heading(ui, t, "Page size (in measurement units)");
    let d = &mut dialog.draft;
    ui.horizontal(|ui| {
        ui.add_space(SCALE_INDENT);
        ui.horizontal_wrapped(|ui| {
            for (axis, words, name, described) in [
                (0, "Width", "pagesetup.scale.page_width", "Page width in measurement units"),
                (1, "Height", "pagesetup.scale.page_height", "Page height in measurement units"),
            ] {
                label(ui, t, words);
                let id = Id::unique(name);
                let on_paper = if axis == 0 { outcome.page.0 } else { outcome.page.1 };
                let text = if axis == 0 { &mut d.real_width } else { &mut d.real_height };
                if !ui.memory(|m| m.has_focus(id)) {
                    *text = length_text(on_paper * k, unit);
                }
                let r =
                    ui.add(egui::TextEdit::singleline(text).id(id).desired_width(REAL_BOX_W).char_limit(FIELD_CHARS).font(theme::font(size::LABEL)));
                let now = text.clone();
                r.widget_info(|| {
                    let mut info = egui::WidgetInfo::labeled(egui::Role::TextInput, true, described);
                    info.current_text_value = Some(now.clone());
                    info
                });
                seen.push((name.to_owned(), r.rect, true));
                let typed = parse_length(text, unit).ok().map(|inches| inches / k).filter(|n| n.is_finite() && *n > 0.0);
                if let Some(length) = typed.filter(|_| r.changed()) {
                    let size = if axis == 0 { (length, outcome.page.1) } else { (outcome.page.0, length) };
                    d.set_typed_size(size, custom);
                }
            }
        });
    });
}

/// The family box: the families of the scale table, in its order. Choosing another family puts its first scale in the scale box.
fn family_box(ui: &mut Ui, d: &mut Draft, enabled: bool, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let shown = family_words(d.scale_family);
    let before = d.scale_family;
    let combo = ui.add_enabled_ui(enabled, |ui| {
        egui::ComboBox::from_id_salt("pagesetup.scale.family")
            .width(SCALE_BOX_W)
            .height(SCALE_LIST_H)
            .selected_text(RichText::new(shown.as_str()).font(theme::font(size::LABEL)))
            .show_ui(ui, |ui| {
                for kind in scale_families() {
                    let item = ui.selectable_label(before == kind, RichText::new(family_words(kind)).font(theme::font(size::LABEL)));
                    seen.push((format!("pagesetup.scale.family.{}", scale_family(kind)), item.rect, true));
                    if item.clicked() && kind != before {
                        d.scale_family = kind;
                        if let Some(first) = first_scale(kind) {
                            d.scale_preset = first.id;
                        }
                    }
                }
            })
    });
    let response = combo.inner.response;
    response.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(egui::Role::ComboBox, enabled, "Drawing scale family");
        info.current_text_value = Some(shown.clone());
        info
    });
    seen.push(("pagesetup.scale.family".to_owned(), response.rect, enabled));
}

/// The scale box: the scales of the family the family box shows, in the table's order. Its rows are `pagesetup.scale.<id>` while it is open.
fn scale_box(ui: &mut Ui, d: &mut Draft, enabled: bool, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let shown = SCALES.iter().find(|s| s.id == d.scale_preset).map_or("", |s| s.name);
    let (kind, before) = (d.scale_family, d.scale_preset);
    let combo = ui.add_enabled_ui(enabled, |ui| {
        egui::ComboBox::from_id_salt("pagesetup.scale.preset")
            .width(SCALE_BOX_W)
            .height(SCALE_LIST_H)
            .selected_text(RichText::new(shown).font(theme::font(size::LABEL)))
            .show_ui(ui, |ui| {
                for preset in SCALES.iter().filter(|s| s.kind == kind) {
                    let item = ui.selectable_label(before == preset.id, RichText::new(preset.name).font(theme::font(size::LABEL)));
                    seen.push((format!("pagesetup.scale.{}", preset.id), item.rect, true));
                    if item.clicked() {
                        d.scale_preset = preset.id;
                    }
                }
            })
    });
    let response = combo.inner.response;
    response.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(egui::Role::ComboBox, enabled, "Pre-defined drawing scale");
        info.current_text_value = Some(shown.to_owned());
        info
    });
    seen.push(("pagesetup.scale.preset".to_owned(), response.rect, enabled));
}

/// A list of the units a custom scale is given in, greyed unless `enabled`.
fn unit_choice(ui: &mut Ui, unit: &mut &'static str, id: &str, enabled: bool, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let combo = ui.add_enabled_ui(enabled, |ui| {
        egui::ComboBox::from_id_salt(id).width(52.0).selected_text(*unit).show_ui(ui, |ui| {
            for choice in UNITS {
                ui.selectable_value(unit, choice, choice);
            }
        })
    });
    let response = combo.inner.response;
    let words = if id.ends_with("paper_unit") { "Unit of the length on paper" } else { "Unit of the length in the drawing" };
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, enabled, words));
    seen.push((id.to_owned(), response.rect, enabled));
}

fn properties_tab(ui: &mut Ui, t: &Tokens, dialog: &mut Dialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.horizontal(|ui| {
        label(ui, t, "Name");
        let response =
            ui.add(egui::TextEdit::singleline(&mut dialog.draft.name).desired_width(220.0).char_limit(NAME_CHARS).font(theme::font(size::LABEL)));
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Page name"));
        seen.push(("pagesetup.name".to_owned(), response.rect, true));
    });
    ui.add_space(4.0);
    // Type: Foreground or Background. A drawing keeps a page that is not a background, so the only one may not be made one. Switching the
    // Type changes no name: a page not made yet keeps the name the dialog offered when it opened (owner ruling 2026-12-12, census part 60 addendum 1).
    ui.horizontal(|ui| {
        label(ui, t, "Type");
        let foreground = ui.radio(!dialog.draft.background, RichText::new("Foreground").font(theme::font(size::LABEL)).color(t.text));
        seen.push(("pagesetup.type.foreground".to_owned(), foreground.rect, true));
        if foreground.clicked() {
            dialog.draft.background = false;
        }
        let can = dialog.can_be_background;
        let background = ui.add_enabled(
            can,
            egui::RadioButton::new(
                dialog.draft.background,
                RichText::new("Background").font(theme::font(size::LABEL)).color(if can { t.text } else { t.text_disabled }),
            ),
        );
        seen.push(("pagesetup.type.background".to_owned(), background.rect, can));
        if !can {
            background.clone().disabled_screen_tip("A drawing keeps one page that is not a background.");
        }
        if background.clicked() {
            dialog.draft.background = true;
        }
    });
    ui.add_space(4.0);
    // Background: None, or one of the drawing's background pages, shown behind this page's shapes. With no background page the only item is None.
    ui.horizontal(|ui| {
        label(ui, t, "Background");
        let shown_name = match dialog.draft.back_page {
            None => "None".to_owned(),
            Some(id) => dialog.backgrounds.iter().find(|(b, _)| *b == id).map_or_else(|| format!("Page {id}"), |(_, name)| name.clone()),
        };
        let combo = egui::ComboBox::from_id_salt("pagesetup.background").width(200.0).selected_text(shown_name.as_str()).show_ui(ui, |ui| {
            ui.selectable_value(&mut dialog.draft.back_page, None, "None");
            for (id, name) in &dialog.backgrounds {
                ui.selectable_value(&mut dialog.draft.back_page, Some(*id), name.as_str());
            }
        });
        combo.response.widget_info(|| combo_info(true, "Background page", &shown_name));
        seen.push(("pagesetup.background".to_owned(), combo.response.rect, true));
    });
    ui.add_space(4.0);
    // Measurement units: the twenty of the list, live. The box shows the units the page will have; a choice is sent on OK as `page.units`.
    ui.horizontal(|ui| {
        label(ui, t, "Measurement units");
        let shown = draft_units(dialog);
        let words = units_words(shown);
        let mut chosen = shown;
        // The unit a click took, the one shown too: a choice stays when the drawing scale chosen after it would give the page another unit.
        let mut picked = None;
        // A list's popup takes its size on the frame it opens, at most the style's `default_area_size` high (400 points): the twenty rows need more, so the size is raised
        // while the box is drawn, and put back after, so that every row shows without a scroll where the window has room.
        let area = ui.ctx().global_style().spacing.default_area_size;
        ui.ctx().global_style_mut(|s| s.spacing.default_area_size.y = area.y.max(UNITS_LIST_HEIGHT));
        let combo = egui::ComboBox::from_id_salt("pagesetup.units").width(200.0).height(UNITS_LIST_HEIGHT).selected_text(words).show_ui(ui, |ui| {
            for m in &MEASURE_UNITS {
                let row = ui.selectable_value(&mut chosen, m.unit, m.name);
                if row.clicked() {
                    picked = Some(m.unit);
                }
                seen.push((format!("pagesetup.units.{}", m.name), row.rect, true));
            }
        });
        ui.ctx().global_style_mut(|s| s.spacing.default_area_size = area);
        combo.response.widget_info(|| combo_info(true, "Measurement units", words));
        seen.push(("pagesetup.units".to_owned(), combo.response.rect, true));
        combo.response.screen_tip("The units the rulers, Size & Position and the page's measurements show in. The drawing scale does not change.");
        if let Some(unit) = picked {
            dialog.draft.units = Some(unit);
        }
    });
    // A page not made yet: "Open page in new window", quiet and clear, since DiaCraft shows a drawing in one window (the census's F375 point).
    if dialog.fresh.is_some() {
        ui.add_space(4.0);
        ui.add_enabled_ui(false, |ui| {
            let mut open = false;
            let r = ui.checkbox(&mut open, RichText::new("Open page in new window").font(theme::font(size::LABEL)));
            seen.push(("pagesetup.new_window".to_owned(), r.rect, false));
            r.disabled_screen_tip("DiaCraft shows a drawing in one window: the new page opens in this one.");
        });
    }
    ui.add_space(4.0);
    ui.add(
        egui::Label::new(
            RichText::new("A page name is kept as typed; the page tab shows it. A background page is shown behind the shapes of the pages that name it, and its own shapes are changed on its own tab.")
                .font(theme::font(size::LABEL))
                .color(t.text_dim),
        )
        .wrap(),
    );
}

// ------------------------------------------------------------------------------------------------------------------ Reorder Pages

impl DiacraftApp {
    /// Opens the Reorder Pages dialog (`page.move`).
    pub(crate) fn open_reorder_pages(&mut self) {
        if self.ui.page_setup.reorder.is_none() {
            let selected = self.current_page();
            self.ui.page_setup.reorder = Some(Reorder { selected, renumber: false, error: None });
        }
    }

    /// The pages the tabs show in order, without the backgrounds: what `page.move` counts places in.
    fn foreground_pages(&self) -> Vec<(u32, String)> {
        self.session.document().map_or_else(Vec::new, |doc| doc.pages.iter().filter(|p| !p.background).map(|p| (p.id, shown(&p.name, 40))).collect())
    }

    fn reorder_dialog(&mut self, ctx: &Context, t: Tokens) {
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(260.0, 380.0);
        let pages = self.foreground_pages();
        if pages.len() < 2 {
            // A page was deleted under the dialog (undo, the control channel): nothing is left to put in order.
            self.ui.page_setup.reorder = None;
            return;
        }
        let Some(mut state) = self.ui.page_setup.reorder.take() else { return };
        if !state.selected.is_some_and(|s| pages.iter().any(|(id, _)| *id == s)) {
            state.selected = pages.first().map(|(id, _)| *id);
        }
        let place = pages.iter().position(|(id, _)| Some(*id) == state.selected).unwrap_or(0);
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let mut moves: Option<usize> = None;
        let mut close = false;
        let modal = egui::Modal::new(Id::unique("reorder_pages_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new("Reorder Pages").font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(6.0);
            heading(ui, &t, "Pages, in the order of the tabs");
            egui::ScrollArea::vertical().id_salt("reorder_list").min_scrolled_height(180.0).max_height(180.0).auto_shrink([false, false]).show(
                ui,
                |ui| {
                    for (id, name) in &pages {
                        let r = ui.selectable_label(state.selected == Some(*id), RichText::new(name).font(theme::font(size::LABEL)).color(t.text));
                        seen.push((format!("reorder.page.{id}"), r.rect, true));
                        if r.clicked() {
                            state.selected = Some(*id);
                        }
                    }
                },
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let up = ui.add_enabled(
                    place > 0,
                    egui::Button::new(RichText::new("Move Up").font(theme::font(size::LABEL))).min_size(egui::vec2(84.0, 26.0)),
                );
                seen.push(("reorder.up".to_owned(), up.rect, place > 0));
                if up.clicked() {
                    moves = Some(place.saturating_sub(1));
                }
                let can_down = place + 1 < pages.len();
                let down = ui.add_enabled(
                    can_down,
                    egui::Button::new(RichText::new("Move Down").font(theme::font(size::LABEL))).min_size(egui::vec2(84.0, 26.0)),
                );
                seen.push(("reorder.down".to_owned(), down.rect, can_down));
                if down.clicked() {
                    moves = Some(place + 1);
                }
            });
            let renumber = ui.checkbox(&mut state.renumber, RichText::new("Update page names").font(theme::font(size::LABEL)).color(t.text));
            seen.push(("reorder.renumber".to_owned(), renumber.rect, true));
            if let Some(error) = &state.error {
                ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                crate::widgets::dialog_help(ui, "reorder_pages", None);
                let button = ui.add(egui::Button::new(RichText::new("Close").font(theme::font(size::LABEL))).min_size(egui::vec2(84.0, 26.0)));
                seen.push(("reorder.close".to_owned(), button.rect, true));
                if button.clicked() {
                    close = true;
                }
            });
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) || ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
            close = true;
        }
        if let (Some(to), Some(id)) = (moves, state.selected) {
            state.error = self.execute("page.move", &json!({"id": id, "to": to, "renumber": state.renumber})).err().map(|e| e.to_string());
        }
        if !close {
            self.ui.page_setup.reorder = Some(state);
        }
    }
}

// ------------------------------------------------------------------------------------------------------------------ Auto Size

/// The commands that put shapes on a page or move them, and so can make the page grow when it has Auto Size on (`docs/editing-commands.md`,
/// "Where it hooks").
const GROWS: [&str; 9] =
    ["shape.drop", "shape.move", "shape.align", "shape.resize", "shape.rotate", "shape.flip", "edit.paste", "shape.duplicate", "text.box"];

/// The most shapes whose places are remembered to find out how far a growth carried the drawing.
const MAX_REFERENCES: usize = 16;

/// What a command that may grow the page needs to remember: the page's size and where a few shapes it does not touch were.
pub(crate) struct Watch {
    page: u32,
    size: (f64, f64),
    references: Vec<(u32, (f64, f64))>,
}

impl DiacraftApp {
    /// Before a command that may make the page grow. **Only a page that grows by itself (Auto Size) and is looked at by a view of its own**
    /// (not one that follows Fit, which shows the whole page whatever it grows to) needs it: `None` for any other command or page.
    pub(crate) fn watch_growth(&mut self, id: &str, params: &Value) -> Option<Watch> {
        if !GROWS.contains(&id) {
            return None;
        }
        let page = params.get("page").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok()).or(self.ui.page)?;
        self.ui.views.get(&page).filter(|view| !view.fitted)?;
        let setup = self.session.document().and_then(|doc| read_setup(doc, page).ok()).filter(|setup| setup.auto_size)?;
        let named: Vec<u64> = params
            .get("ids")
            .and_then(Value::as_array)
            .map(|list| list.iter().filter_map(Value::as_u64).collect())
            .or_else(|| params.get("id").and_then(Value::as_u64).map(|id| vec![id]))
            .unwrap_or_default();
        if !self.ensure_scene(page) {
            return None;
        }
        let scene = self.ui.edit.scene()?;
        let references = scene
            .items
            .iter()
            .filter(|item| item.kind != crate::edit::scene::Kind::Connector && !named.contains(&u64::from(item.id)))
            .take(MAX_REFERENCES)
            .map(|item| (item.id, item.pin))
            .collect();
        Some(Watch { page, size: (setup.width, setup.height), references })
    }

    /// After the command: the drawing is read again (the scene and the picture follow the revision), and **when the page grew on its left or its
    /// bottom the view follows the drawing**: the engine carried every shape, so a shape the command did not touch is the measure of how far, and the
    /// view's middle moves by as much, so that nothing jumps on the screen. A page that grew right or up has carried nothing.
    pub(crate) fn settle_growth(&mut self, watch: Watch) {
        let Some(now) = self.session.document().and_then(|doc| read_setup(doc, watch.page).ok()) else { return };
        if (now.width - watch.size.0).abs() < 1e-9 && (now.height - watch.size.1).abs() < 1e-9 {
            return;
        }
        if !self.ensure_scene(watch.page) {
            return;
        }
        let carried = self
            .ui
            .edit
            .scene()
            .and_then(|scene| watch.references.iter().find_map(|(id, was)| scene.get(*id).map(|item| (item.pin.0 - was.0, item.pin.1 - was.1))));
        if let (Some((dx, dy)), Some(view)) = (carried, self.ui.views.get_mut(&watch.page))
            && dx.is_finite()
            && dy.is_finite()
        {
            view.center = (view.center.0 + dx, view.center.1 + dy);
        }
    }
}

#[cfg(test)]
mod tests {
    use diacraft_units::Unit::{Foot, Inch, Millimetre};

    use super::*;

    #[test]
    fn a_listed_scale_reads_in_the_custom_boxes_with_its_drawing_length_in_a_whole_unit() {
        // 1 : 1000 is 1 mm and 1 m, as the census read it.
        assert_eq!(scale_length((1.0, Millimetre), false), ("1".to_owned(), "mm"));
        assert_eq!(scale_length((1000.0, Millimetre), true), ("1".to_owned(), "m"));
        // Ours for the rest: the largest unit of the kind in which the length is whole.
        assert_eq!(scale_length((500.0, Millimetre), true), ("50".to_owned(), "cm"));
        assert_eq!(scale_length((25.0, Millimetre), true), ("25".to_owned(), "mm"));
        assert_eq!(scale_length((1.0, Foot), true), ("1".to_owned(), "ft"));
        assert_eq!(scale_length((10.0, Foot), true), ("10".to_owned(), "ft"));
        assert_eq!(scale_length((3.0 / 32.0, Inch), false), ("0.09375".to_owned(), "in"));
        assert_eq!(scale_length((1.0, Inch), true), ("1".to_owned(), "in"));
    }

    #[test]
    fn pre_defined_scale_opens_on_metric_one_to_a_thousand() {
        assert_eq!(opening_scale(), (METRIC, "metric_1_1000"));
    }

    #[test]
    fn a_background_name_avoids_a_pages_universal_name_too() {
        let mut session = diacraft_engine::Session::new();
        session.execute("file.new", &json!({})).unwrap();
        session
            .edit_if("test", |doc| {
                let page = std::sync::Arc::make_mut(doc.pages.get_mut(0).unwrap());
                page.name_u = Some(std::sync::Arc::from("Background-1"));
                Ok(((), true))
            })
            .unwrap();
        assert_eq!(background_name(session.document().unwrap()), "Background-2");
    }
}
