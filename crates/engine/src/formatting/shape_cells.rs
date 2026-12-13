//! `shape.format`: the Fill and Line cells of shapes.
//!
//! **What each parameter writes** (a cell of the shape itself, never of a style, a master or the theme):
//!
//! | Parameter | Cells |
//! |---|---|
//! | `fill` a colour | `FillForegnd` (`RGB(r,g,b)` and its hex); `FillPattern` 1 unless it is 1 to 40 already or a fill pattern master, `FillGradientEnabled` 0 unless it is 0 |
//! | `fill` a theme colour | `FillForegnd` as `THEMEGUARD(THEMEVAL("AccentColor2"))` with the colour it works out to, and (`theme/palette.rs`) |
//! | `fill` default | `FillForegnd`, `FillPattern` and `FillGradientEnabled` as the call `THEMEVAL()`, which hands them to the theme (ours) |
//! | `fill` none | `FillPattern` 0 ("paints nothing, whatever else is set"); the colours are not touched |
//! | `line` a colour, a theme colour, default | `LineColor`: `LinePattern` 1 unless it is 1 to 23 already or a line pattern master, `LineGradientEnabled` 0 unless it is 0; a theme colour is a formula as for the fill; default writes `LineColor` and `LinePattern` as `THEMEVAL()` |
//! | `line` none | `LinePattern` 0 |
//! | `weight` | `LineWeight`, the points over 72 in inches on paper |
//! | `pattern` | `LinePattern` (0 to 23) |
//! | `begin_arrow`, `end_arrow` | `BeginArrow`, `EndArrow` (0 to 45; 254 is a master named by `USE`) |
//! | `begin_arrow_size`, `end_arrow_size` | `BeginArrowSize`, `EndArrowSize` (0 to 6: very small, small, medium, large, extra large, jumbo, colossal) |
//! | `begin_marker`, `end_marker` (DiaCraft's line ends, `line_styles`) | the design's master is copied into the drawing, and `BeginArrow` or `EndArrow` is `USE("<master>")` with the value 254 |
//! | `dash_style` (DiaCraft's dash styles) | `LinePattern` the style's stand-in, `LineCap` the style's cap, and the `User` row `DiaCraftDash` the style's id (`pattern` clears the row; any other pattern ends the style, since it is drawn only while the pattern is its stand-in) |
//! | `rounding` | `Rounding`, in drawing units |
//! | `fill_transparency` | `FillForegndTrans`, a share on half-percent steps; beside a hatch or stipple also `FillBkgndTrans`; beside a gradient the `GradientStopColorTrans` of every stop |
//! | `line_transparency` | `LineColorTrans`, a share on half-percent steps; beside a line gradient the `GradientStopColorTrans` of every stop of `LineGradient` |
//! | `fill_pattern` | `FillPattern` (1 solid, 2 to 24 hatches and stipples): a gradient the shape had is turned off, `FillGradientEnabled` 0 (the pattern would not paint under it) |
//! | `fill_background` | `FillBkgnd`: what lies between the marks of a pattern |
//! | `fill_pattern_master`, `line_pattern_master` (a built-in pattern master) | the master is copied into the drawing, and `FillPattern` or `LinePattern` is `USE("<master>")` with the value 254; a fill's gradient is turned off, and a line's dash style ends |
//! | `line_cap` | `LineCap`: 0 round, 1 flat, 2 square (what files draw, whatever MS-VSDX names them) |
//! | `compound` | `CompoundType` (0 to 4) |
//!
//! Our rule (no specification says what picking a colour does to the pattern): a colour that cannot be seen would be a
//! command that does nothing, so a colour on a shape whose pattern is none, or a theme marker, makes the pattern solid, and a
//! colour on a shape that paints a gradient turns the gradient off (the gradient is painted in place of the colour). A hatch
//! pattern (2 to 40 on a fill) stays: the colour is the hatch's foreground. A pattern master (254, named by its `USE`) stays too, with its formula: the colour is
//! the master's foreground. **Are for a shape the command names**: a member reached through a group that draws no line (no
//! fill) keeps it so, and is given the colour and not the pattern (ours), and a member filled with its own line colour is left by every fill setting (ours).
//!
//! **A theme colour or default on a shape of a themed page** makes sure the shape reads the page's theme: it follows the page's `Theme` style for the families that have no style
//! of their own (as a shape put on the page does), and the scheme cells that send it to its page are written 65534 where it does not read them so (`quick.rs`'s `plan_scheme`), so
//! that what the formula answers is the page's theme and not the table of a drawing with none. A page with no theme needs none of this: the formula answers the table, and a theme
//! applied later links the shape and works the formula out again.

use diacraft_doc::{CellAddr, Document, Reading, Resolver, RowKey, SectionKey, SheetRef};

use super::look::{Reader, eval_ctx};
use super::quick::plan_scheme;
use super::{Edits, New, Rgb, fill_is_line, keeps_none, resolved_number, targets_reached};
use crate::draw::Problem;
use crate::line_styles::{self, DashStyle, EndDesign};
use crate::theme::{PICK_PREFIX, ThemePick, follow_page_theme_refs, pick_colour, selection_of};

/// A paint: a colour, a colour of the page's theme, the theme's own colouring of the shape, or none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paint {
    None,
    Colour(Rgb),
    /// A colour picked from the page's theme, with a tint: a formula that follows the theme.
    Theme(ThemePick),
    /// Use Default: the cells the theme answers.
    Default,
}

impl Paint {
    /// Whether it needs the shape to read the page's theme.
    pub(super) fn is_themed(self) -> bool {
        matches!(self, Paint::Theme(_) | Paint::Default)
    }
}

/// The paint a command's parameter `key` names: `#RRGGBB`, `theme:accent2` or `theme:accent2:40` (a theme colour and its tint), `default`, and `none` where `allow_none`. A refusal is in
/// words, and says what the parameter takes.
pub fn parse_paint(text: &str, key: &str, allow_none: bool) -> Result<Paint, Problem> {
    let word = text.trim();
    if allow_none && word.eq_ignore_ascii_case("none") {
        return Ok(Paint::None);
    }
    if word.eq_ignore_ascii_case("default") {
        return Ok(Paint::Default);
    }
    let pick = word.get(..PICK_PREFIX.len()).filter(|p| p.eq_ignore_ascii_case(PICK_PREFIX)).and_then(|_| word.get(PICK_PREFIX.len()..));
    if let Some(pick) = pick {
        return ThemePick::parse(pick).map(Paint::Theme).map_err(|words| Problem::bad(format!("`{key}` {words}")));
    }
    Rgb::parse(word).map(Paint::Colour).ok_or_else(|| {
        let none = if allow_none { ", none" } else { "" };
        Problem::bad(format!(
            "`{key}` must be a colour like #3C78D8{none}, default or theme:accent2 (a colour of the theme, and theme:accent2:40 for a lighter shade of it); not `{}`",
            crate::error::shown(text)
        ))
    })
}

/// What `shape.format` sets; a field left `None` is left alone.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShapeFormat {
    pub fill: Option<Paint>,
    pub line: Option<Paint>,
    /// Points on paper.
    pub weight: Option<f64>,
    /// 0 to 23.
    pub pattern: Option<u8>,
    /// 0 to 45.
    pub begin_arrow: Option<u8>,
    pub end_arrow: Option<u8>,
    /// 0 to 6: the size class of each line end.
    pub begin_arrow_size: Option<u8>,
    pub end_arrow_size: Option<u8>,
    /// Drawing units.
    pub rounding: Option<f64>,
    /// Percent, 0 (opaque) to 100 (clear).
    pub fill_transparency: Option<f64>,
    pub line_transparency: Option<f64>,
    /// 1 to 24.
    pub fill_pattern: Option<u8>,
    pub fill_background: Option<Rgb>,
    /// 0 round, 1 flat, 2 square.
    pub line_cap: Option<u8>,
    /// 0 to 4.
    pub compound: Option<u8>,
    /// One of DiaCraft's line ends at the start of the line.
    pub begin_marker: Option<&'static EndDesign>,
    /// One of DiaCraft's line ends at the finish of the line.
    pub end_marker: Option<&'static EndDesign>,
    /// One of DiaCraft's dash styles.
    pub dash_style: Option<&'static DashStyle>,
    /// A built-in fill pattern master, by its id: brought into the drawing, and `FillPattern` names it by `USE` with the value 254.
    pub fill_pattern_master: Option<String>,
    /// A built-in line pattern master, by its id: brought into the drawing, and `LinePattern` names it by `USE`.
    pub line_pattern_master: Option<String>,
}

/// Points to a paper inch.
const POINTS_PER_INCH: f64 = 72.0;

/// Sets what `format` names on the shapes `ids` of a page, and the shapes inside them. → how many shapes were written to; the
/// document is not touched when that is none.
pub fn format_shapes(doc: &mut Document, page: u32, ids: &[u32], format: &ShapeFormat) -> Result<usize, Problem> {
    let targets = targets_reached(doc, page, ids)?;
    // A theme colour or default is answered by the page's theme: the shapes follow it (the module documentation).
    let themed = format.fill.is_some_and(Paint::is_themed) || format.line.is_some_and(Paint::is_themed);
    let page_is_themed = themed && selection_of(doc, page).is_some_and(|s| s.is_themed());
    if page_is_themed {
        // One pass over the places already resolved, charged and capped (the finding of the security scan: a pass for each shape walked the page once for each).
        let shapes: Vec<_> = targets.iter().map(|target| target.at.clone()).collect();
        follow_page_theme_refs(doc, page, &shapes)?;
    }
    // The masters of the line ends are in the drawing before a cell names one (the edit is thrown away whole if nothing else is written).
    let mut ends = [None, None];
    if !targets.is_empty() {
        for (slot, design) in ends.iter_mut().zip([format.begin_marker, format.end_marker]) {
            if let Some(design) = design {
                let id = line_styles::build::ensure_master(doc, design).map_err(|e| Problem::failed(format!("the line end's master: {e}")))?;
                *slot = line_styles::build::use_formula(doc, id);
                if slot.is_none() {
                    return Err(Problem::failed("the line end's master has no name to use"));
                }
            }
        }
    }
    // The masters of the patterns, the same way: a master the drawing holds already is the one named.
    let mut patterns = [None, None];
    if !targets.is_empty() {
        for (slot, key) in patterns.iter_mut().zip([format.fill_pattern_master.as_deref(), format.line_pattern_master.as_deref()]) {
            if let Some(key) = key {
                let spec =
                    crate::stencil::find_master(key).ok_or_else(|| Problem::bad(format!("no built-in master `{}`", crate::error::shown(key))))?;
                let id = crate::stencil::ensure_master(doc, spec).map_err(|e| {
                    let problem = Problem::from(e);
                    Problem { message: format!("the pattern's master: {}", problem.message), ..problem }
                })?;
                *slot = line_styles::build::use_formula(doc, id);
                if slot.is_none() {
                    return Err(Problem::failed("the pattern's master has no name to use"));
                }
            }
        }
    }
    let picked =
        Picked { fill: picked_value(doc, page, format.fill), line: picked_value(doc, page, format.line), scheme: page_is_themed, ends, patterns };
    let mut edits = Edits::default();
    let mut formatted = 0_usize;
    {
        let mut ctx = eval_ctx();
        let reader = Reader::new(doc, &mut ctx);
        for target in &targets {
            edits.begin();
            let before = edits.len();
            plan(doc, &reader, &SheetRef::Shape(target.at.clone()), format, &picked, target.through_group, &mut edits);
            formatted = formatted.saturating_add(usize::from(edits.len() > before));
        }
    }
    if edits.is_empty() {
        return Ok(0);
    }
    edits.apply(doc, page)?;
    Ok(formatted)
}

/// Writes `paint`, a colour or a colour of the theme, into the **first colour of the fill** of the shape `id` of a page, and nothing else: `FillForegnd`, and the first stop of its gradient
/// (`GradientStopColor` of the `FillGradient` row 0) when the shape paints one. The pattern, the gradient's other stops and its layout stay as they are, unlike `shape.format`'s, which turns
/// a gradient off. It is what Background Color writes into the ground of a page design (`draw/decor`). A colour of the theme is the formula, and on a themed page makes
/// the shape read its page's theme first, as `shape.format` does. → whether anything changed (a colour the cells hold already is no change). `none` and `default` mean nothing here: the caller
/// turns `default` into a colour, and both are refused.
pub(crate) fn paint_first_ink(doc: &mut Document, page: u32, id: u32, paint: Paint) -> Result<bool, Problem> {
    if matches!(paint, Paint::None | Paint::Default) {
        return Err(Problem::bad("the first colour of a fill is a colour or a colour of the theme"));
    }
    let at = super::first_leaf(doc, page, id)?;
    let page_is_themed = paint.is_themed() && selection_of(doc, page).is_some_and(|s| s.is_themed());
    // A link or a scheme cell written to follow the theme is a change too: the sheet held here makes the write copy it, so a new sheet says one was made.
    let sheet_was = doc.shape(&at).map(|shape| std::sync::Arc::clone(&shape.sheet));
    if page_is_themed {
        follow_page_theme_refs(doc, page, std::slice::from_ref(&at))?;
    }
    let followed = match (&sheet_was, doc.shape(&at)) {
        (Some(was), Some(now)) => !std::sync::Arc::ptr_eq(was, &now.sheet),
        _ => false,
    };
    let value = picked_value(doc, page, Some(paint));
    let new = colour_new(paint, value.as_ref()).ok_or_else(|| Problem::bad("the first colour of a fill is a colour or a colour of the theme"))?;
    let sheet = SheetRef::Shape(at);
    let mut edits = Edits::default();
    {
        let mut ctx = eval_ctx();
        let reader = Reader::new(doc, &mut ctx);
        edits.begin();
        if page_is_themed {
            plan_scheme(doc, &reader, &sheet, &mut edits);
        }
        edits.put(doc, &sheet, direct(FILL.colour), &new);
        if gradient_on(&reader, &sheet, FILL.gradient) && super::holds_row(doc, &sheet, "FillGradient", 0) {
            edits.put(doc, &sheet, row_addr("FillGradient", 0, "GradientStopColor"), &new);
        }
    }
    if edits.is_empty() {
        return Ok(followed);
    }
    edits.apply(doc, page)?;
    Ok(true)
}

fn direct(name: &str) -> CellAddr {
    CellAddr::direct(name)
}

/// What the theme colours of a command come to, worked out once: the value their cells hold until the recalculation that follows the write.
struct Picked {
    fill: Option<String>,
    line: Option<String>,
    /// Whether the page selects a theme, so that a shape is made to read it.
    scheme: bool,
    /// The `USE` formulas of the line ends asked for at the start and at the finish.
    ends: [Option<String>; 2],
    /// The `USE` formulas of the fill pattern and the line pattern asked for.
    patterns: [Option<String>; 2],
}

/// The colour `paint` comes to on `page` when it is a theme colour, as the text a colour cell holds (`#rrggbb`); black where the theme cannot answer it.
fn picked_value(doc: &Document, page: u32, paint: Option<Paint>) -> Option<String> {
    match paint? {
        Paint::Theme(pick) => Some(pick_colour(doc, page, pick).unwrap_or(Rgb(0, 0, 0)).hex()),
        Paint::None | Paint::Colour(_) | Paint::Default => None,
    }
}

/// What a colour cell is given for a colour or a theme colour; `None` for the paints that write no colour of their own.
pub(super) fn colour_new(paint: Paint, value: Option<&String>) -> Option<New> {
    match paint {
        Paint::Colour(colour) => Some(New::Colour(colour)),
        Paint::Theme(pick) => Some(New::Theme { formula: pick.formula(), value: value.cloned().unwrap_or_else(|| "#000000".to_owned()) }),
        Paint::Default => Some(New::Themed),
        Paint::None => None,
    }
}

/// The cells a fill and a line are written in: their names, and the highest pattern number that paints (a colour cannot be seen under a pattern that does not).
struct Side {
    colour: &'static str,
    pattern: &'static str,
    gradient: &'static str,
    most_pattern: f64,
    /// What Use Default hands to the theme.
    defaults: &'static [&'static str],
}

const FILL: Side = Side {
    colour: "FillForegnd",
    pattern: "FillPattern",
    gradient: "FillGradientEnabled",
    most_pattern: 40.0,
    defaults: &["FillForegnd", "FillPattern", "FillGradientEnabled"],
};
const LINE: Side = Side {
    colour: "LineColor",
    pattern: "LinePattern",
    gradient: "LineGradientEnabled",
    most_pattern: 23.0,
    defaults: &["LineColor", "LinePattern"],
};

/// What `paint` writes for the fill or the line of one shape (the module documentation's table): none turns the pattern off, default hands the cells to the theme, and a colour or a theme colour is
/// written with the pattern that shows it. **A shape reached through a group that draws none of it keeps it so** (`hidden`): its colour is written and its
/// pattern is left, so that a figure's colour never turns on the box of a name or the frame of a text.
fn plan_side(
    doc: &Document,
    reader: &Reader<'_, '_>,
    sheet: &SheetRef,
    side: &Side,
    (paint, value): (Paint, Option<&String>),
    hidden: bool,
    edits: &mut Edits,
) {
    let mut put = |name: &str, new: New| {
        edits.put(doc, sheet, direct(name), &new);
    };
    match paint {
        Paint::None => put(side.pattern, New::whole(0)),
        Paint::Default => {
            for name in side.defaults.iter().filter(|name| !(hidden && **name == side.pattern)) {
                put(name, New::Themed);
            }
        }
        Paint::Colour(_) | Paint::Theme(_) => {
            if let Some(new) = colour_new(paint, value) {
                put(side.colour, new);
            }
            if hidden {
                return;
            }
            if !resolved_number(reader, sheet, &direct(side.pattern)).is_some_and(|n| (1.0..=side.most_pattern).contains(&n))
                && !keeps_pattern_master(reader, sheet, side.pattern)
            {
                put(side.pattern, New::whole(1));
            }
            if gradient_on(reader, sheet, side.gradient) {
                put(side.gradient, New::whole(0));
            }
        }
    }
}

/// Whether a fill or line pattern cell is a pattern master: it holds 254 and names the master by a `USE` formula. Such a pattern stays on a colour-only edit, since the
/// colour is the master's foreground.
fn keeps_pattern_master(reader: &Reader<'_, '_>, sheet: &SheetRef, name: &str) -> bool {
    let addr = direct(name);
    if resolved_number(reader, sheet, &addr) != Some(254.0) {
        return false;
    }
    reader
        .res
        .resolve(sheet, &addr)
        .and_then(|found| found.formula.cell)
        .and_then(|cell| cell.formula.text())
        .is_some_and(|formula| formula.trim_start().get(..4).is_some_and(|head| head.eq_ignore_ascii_case("USE(")))
}

/// Plans the writes for one shape. `through_group` says it was reached through a group the person named.
fn plan(doc: &Document, reader: &Reader<'_, '_>, sheet: &SheetRef, f: &ShapeFormat, picked: &Picked, through_group: bool, edits: &mut Edits) {
    // The shape reads the page's theme for what a theme colour or default asks of it.
    if picked.scheme && (f.fill.is_some_and(Paint::is_themed) || f.line.is_some_and(Paint::is_themed)) {
        plan_scheme(doc, reader, sheet, edits);
    }
    // A mark filled with its own line colour is left by every fill setting, and a member that draws no fill or no line keeps its pattern.
    let fill_follows_line = fill_is_line(reader, sheet, through_group);
    let no_fill = keeps_none(reader, sheet, through_group, FILL.pattern);
    let no_line = keeps_none(reader, sheet, through_group, LINE.pattern);
    if let Some(paint) = f.fill.filter(|_| !fill_follows_line) {
        plan_side(doc, reader, sheet, &FILL, (paint, picked.fill.as_ref()), no_fill, edits);
    }
    if let Some(paint) = f.line {
        plan_side(doc, reader, sheet, &LINE, (paint, picked.line.as_ref()), no_line, edits);
    }
    // After the colours, so that an explicit pattern wins over the one a colour makes.
    if !fill_follows_line {
        plan_fill(doc, reader, sheet, (f, picked.patterns[0].as_ref()), no_fill, edits);
    }
    let mut put_at = |addr: CellAddr, new: New| {
        edits.put(doc, sheet, addr, &new);
    };
    let mut put = |name: &str, new: New| put_at(direct(name), new);
    if let Some(points) = f.weight {
        put("LineWeight", New::number(points / POINTS_PER_INCH));
    }
    // An explicit pattern after a colour wins: the later plan for a cell replaces the earlier in the batch. A member that draws no line keeps none.
    // What the `User` row of a dash style is to hold, if it is to change.
    let mut dash_row = None;
    if let Some(pattern) = f.pattern.filter(|pattern| !(no_line && *pattern != 0)) {
        put("LinePattern", New::whole(u32::from(pattern)));
        // A pattern chosen ends a style the shape wears, even when it is the style's own stand-in.
        if wears_style(reader, sheet) {
            dash_row = Some(String::new());
        }
    }
    if let Some(style) = f.dash_style.filter(|_| !no_line) {
        put("LinePattern", New::whole(u32::from(style.stand_in)));
        put("LineCap", New::whole(u32::from(style.cap)));
        dash_row = Some(style.id.to_owned());
    }
    // A line pattern master: the cell names it by `USE`, and a dash style the shape wore ends.
    if let Some(formula) = picked.patterns[1].as_ref().filter(|_| !no_line) {
        put("LinePattern", New::Formula { formula: formula.clone(), value: "254".to_owned() });
        if wears_style(reader, sheet) {
            dash_row = Some(String::new());
        }
    }
    for (name, formula) in ["BeginArrow", "EndArrow"].into_iter().zip(&picked.ends) {
        if let Some(formula) = formula {
            put(name, New::Formula { formula: formula.clone(), value: "254".to_owned() });
        }
    }
    if let Some(arrow) = f.begin_arrow {
        put("BeginArrow", New::whole(u32::from(arrow)));
    }
    if let Some(arrow) = f.end_arrow {
        put("EndArrow", New::whole(u32::from(arrow)));
    }
    if let Some(size) = f.begin_arrow_size {
        put("BeginArrowSize", New::whole(u32::from(size)));
    }
    if let Some(size) = f.end_arrow_size {
        put("EndArrowSize", New::whole(u32::from(size)));
    }
    if let Some(rounding) = f.rounding {
        put("Rounding", New::number(rounding));
    }
    if let Some(id) = dash_row {
        put_at(dash_addr(), New::Value(id));
    }
    if let Some(percent) = f.line_transparency {
        put_at(direct("LineColorTrans"), New::number(share(percent)));
        if gradient_on(reader, sheet, "LineGradientEnabled") {
            for ix in stop_rows(&reader.res, sheet, "LineGradient") {
                put_at(row_addr("LineGradient", ix, "GradientStopColorTrans"), New::number(share(percent)));
            }
        }
    }
    if let Some(cap) = f.line_cap {
        put_at(direct("LineCap"), New::whole(u32::from(cap)));
    }
    if let Some(compound) = f.compound {
        put_at(direct("CompoundType"), New::whole(u32::from(compound)));
    }
}

/// What `fill_pattern`, `fill_background` and `fill_transparency` write for one shape. A member that draws no fill (`no_fill`) keeps none: the hatch is not put on it.
fn plan_fill(
    doc: &Document,
    reader: &Reader<'_, '_>,
    sheet: &SheetRef,
    (f, master): (&ShapeFormat, Option<&String>),
    no_fill: bool,
    edits: &mut Edits,
) {
    let mut put_at = |addr: CellAddr, new: New| {
        edits.put(doc, sheet, addr, &new);
    };
    if let Some(pattern) = f.fill_pattern.filter(|pattern| !(no_fill && *pattern != 0)) {
        put_at(direct("FillPattern"), New::whole(u32::from(pattern)));
        if gradient_on(reader, sheet, "FillGradientEnabled") {
            put_at(direct("FillGradientEnabled"), New::whole(0));
        }
    }
    // A fill pattern master: the cell names it by `USE` and holds 254, and a gradient is turned off.
    if let Some(formula) = master.filter(|_| !no_fill) {
        put_at(direct("FillPattern"), New::Formula { formula: formula.clone(), value: "254".to_owned() });
        if gradient_on(reader, sheet, "FillGradientEnabled") {
            put_at(direct("FillGradientEnabled"), New::whole(0));
        }
    }
    if let Some(colour) = f.fill_background {
        put_at(direct("FillBkgnd"), New::Colour(colour));
    }
    if let Some(percent) = f.fill_transparency {
        put_at(direct("FillForegndTrans"), New::number(share(percent)));
        let pattern =
            f.fill_pattern.map(f64::from).or_else(|| resolved_number(reader, sheet, &direct("FillPattern"))).map_or(1, |n| n.round() as i64);
        if (2..=24).contains(&pattern) {
            put_at(direct("FillBkgndTrans"), New::number(share(percent)));
        }
        // A gradient is painted in place of the colours, and its transparency is the stops': the same on every stop is one over the whole shape.
        if gradient_on(reader, sheet, "FillGradientEnabled") && f.fill_pattern.is_none() {
            for ix in stop_rows(&reader.res, sheet, "FillGradient") {
                put_at(row_addr("FillGradient", ix, "GradientStopColorTrans"), New::number(share(percent)));
            }
        }
    }
}

/// The cell of the `User` row that names a shape's dash style.
fn dash_addr() -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(diacraft_render::DASH_ROW), "Value")
}

/// Whether the shape names a dash style, its own or one it inherits.
fn wears_style(reader: &Reader<'_, '_>, sheet: &SheetRef) -> bool {
    reader.res.resolve(sheet, &dash_addr()).is_some_and(|found| found.value.cell.and_then(|c| c.value.as_ref()).is_some_and(|v| !v.text().is_empty()))
}

/// The share (0 to 1) a percentage is, on the half-percent steps files hold ("a writer rounds these to the nearest 0.005").
pub(crate) fn share(percent: f64) -> f64 {
    if percent.is_finite() { ((percent * 2.0).round() / 200.0).clamp(0.0, 1.0) } else { 0.0 }
}

/// The `IX` of the stop rows of a gradient section the shape reads now (its own and its style's, merged: a row deleted here is not one).
pub(super) fn stop_rows(res: &Resolver<'_>, sheet: &SheetRef, section: &str) -> Vec<u32> {
    let Some(rows) = effective_stop_rows(res, sheet, section) else { return Vec::new() };
    rows.iter()
        .filter_map(|row| match row.key {
            RowKey::Ix(ix) => Some(ix),
            RowKey::Name(_) => None,
        })
        .take(MAX_STOP_ROWS)
        .collect()
}

/// The rows of a gradient section a shape reads, merged along its master and styles, **for a section of at most [`MAX_ROWS_COUNTED`] rows in all**: a hostile file may hold a hundred
/// thousand rows of stops (counts ten), and a section past the bound is read as one with no stops, counted before any row is merged.
pub(super) fn effective_stop_rows<'a>(res: &'a Resolver<'_>, sheet: &SheetRef, section: &str) -> Option<Vec<diacraft_doc::EffectiveRow<'a>>> {
    res.effective_rows_within(sheet, &SectionKey::new(section, None), MAX_ROWS_COUNTED)?.ok()
}

/// The most rows a gradient section holds (the shape's, its master's and its styles' together) for the controls to read it.
pub(super) const MAX_ROWS_COUNTED: usize = 256;

/// The most stop rows of a section read for one shape: counts ten, and a hostile file may hold thousands.
pub(super) const MAX_STOP_ROWS: usize = 10;

/// The cell `name` of a row `ix` of a section.
pub(super) fn row_addr(section: &str, ix: u32, name: &str) -> CellAddr {
    CellAddr::in_row(section, None, RowKey::Ix(ix), name)
}

/// Whether a gradient flag reads as set: any value but 0 and an empty one (the theme marker included, which the theme answers), **and for a cell that holds a formula and no
/// saved value what the formula works out to**: the picture draws the gradient that a flag of `1` and no value turns on, so a colour chosen for the fill
/// turns it off as it does a flag that was saved.
fn gradient_on(reader: &Reader<'_, '_>, sheet: &SheetRef, name: &str) -> bool {
    match reader.held(sheet, &direct(name)).map(|value| value.reading()) {
        None | Some(Reading::Empty) => false,
        Some(Reading::Number(n)) => n != 0.0,
        Some(_) => true,
    }
}
