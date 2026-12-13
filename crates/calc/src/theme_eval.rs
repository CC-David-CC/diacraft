//! What a theme part answers.
//! The effects beside the
//! shadow are in `theme_effects.rs`.
//!
//! **The route.** A call finds its parts by the scheme numbers of the sheet (`vt:schemeID`'s `schemeEnum`, never a part's place; a number no part holds takes the first part):
//! the colour scheme's part for colours, the theme scheme's part for the style variants
//! a Quick Style matrix of 100 to 103 reads, and the effect scheme's or the connector scheme's for the lists (a 1-D shape is
//! a connector at `QuickStyleType` 0). The Quick Style matrix of the property's family then picks an entry and the Quick Style colour
//! cell picks the colour that stands for `phClr`.
//!
//! **What stands where the theme cannot say.** A matrix of 0 and a cell the entry does not give take the root style's cell; a colour
//! past a list takes the no-theme table. A part, list or entry that could not be read (the reader left it `None`) and a
//! property this evaluator does not work out are [`Value::Unsupported`], so the saved value stands; a stop colour past its entry's list is `#N/A`
//! (project rule), which the renderer reads as a row with no colour, and its transparency and position take the root style's cell.
//!
//! **Budget.** Every part walked, every entry's modifier and every candidate of the contrast step costs a step, before the work; every list
//! is capped by the reader, so a call is bounded whatever the file holds.

use diacraft_color::{ColorTransform, SchemeSlot};
use diacraft_doc::{
    CellAddr, Document, EffectEntry, FillEntry, FillToRect, GradientEntry, GradientKind, LineEntry, LineEx, SchemeId, ShadowEntry, SheetRef, Theme,
    ThemeBase, ThemeColour, VarStyle,
};
use diacraft_units::{Quantity, Unit};

use crate::eval::Evaluator;
use crate::fn_color::{THEMEVAL_COLOURS, rgb_of, to_hls};
use crate::rules::LOOP_ERROR;
use crate::theme_colour::apply;
use crate::theme_names::{P, StopWhat, root_cell, table_name};
use crate::value::{CellError, Rgb, Value};

/// EMU in an inch.
const EMU_PER_INCH: f64 = 914_400.0;

/// 60000ths of a degree to a degree (DrawingML's angle unit).
pub(crate) const DIR_PER_DEGREE: f64 = 60_000.0;

/// MS-VSDX's contrast limits, 16.66 and 72.92 percent, on the 0 to 240 scale (our reading).
const CONTRAST_GAP: i64 = 40;
const DARK_BACKGROUND_TOP: i64 = 175;

pub(crate) type Out<T> = Result<T, Value>;

pub(crate) fn unsupported() -> Value {
    Value::unsupported("THEMEVAL")
}

fn spent() -> Value {
    Value::Error(LOOP_ERROR)
}

/// The Quick Style colour cell that stands for `phClr` in an entry of a family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum QColour {
    Fill,
    Line,
    Font,
    Shadow,
}

impl QColour {
    fn cell(self) -> &'static str {
        match self {
            QColour::Fill => "QuickStyleFillColor",
            QColour::Line => "QuickStyleLineColor",
            QColour::Font => "QuickStyleFontColor",
            QColour::Shadow => "QuickStyleShadowColor",
        }
    }
}

/// What a call selected: the parts and the shape's kind.
pub(crate) struct Sel<'d> {
    pub sheet: SheetRef,
    /// The part of the colour scheme: the slots, the background and the colour variants.
    pub colour: &'d Theme,
    /// The part of the theme scheme: the style variants a Quick Style matrix of 100 to 103 reads.
    pub theme: &'d Theme,
    /// The part whose lists answer: the effect scheme's, or the connector scheme's.
    pub lists: &'d Theme,
    /// The part of the font scheme.
    pub font: &'d Theme,
    pub connector: bool,
    /// The master of a custom colour set (`ColorSchemeIndex` 65535): its `User` rows give the nine colours and the variant colours in
    /// place of the colour scheme's part.
    pub custom: Option<u32>,
}

/// The number of a colour scheme a master gives.
const CUSTOM_SCHEME: f64 = 65535.0;

/// The `User` rows of a custom set's master in the order of the Quick Style colour numbers 0 to 8.
const CUSTOM_COLOUR_ROWS: [&str; 9] = [
    "msvThemeDarkColor",
    "msvThemeLightColor",
    "msvThemeAccentColor",
    "msvThemeAccentColor2",
    "msvThemeAccentColor3",
    "msvThemeAccentColor4",
    "msvThemeAccentColor5",
    "msvThemeAccentColor6",
    "msvThemeBackgroundColor",
];

/// The rows of the seven variant colours of a custom set, which has no colour variants in its part.
const CUSTOM_VARIANT_ROWS: [&str; 7] = [
    "msvThemeVariantColor1",
    "msvThemeVariantColor2",
    "msvThemeVariantColor3",
    "msvThemeVariantColor4",
    "msvThemeVariantColor5",
    "msvThemeVariantColor6",
    "msvThemeVariantColor7",
];

/// The theme's own colours where a custom set cannot be read: the part of the page's theme whose colour scheme has the theme's number, else
/// the first part of the page's theme that is no custom set's, else the first part that is none, else the first part. The first of these is asked for
/// because a colour set's copy of the theme is no custom set's and holds other colours.
fn own_colours(doc: &Document, theme: f64) -> Option<&Theme> {
    let wanted = index_of(theme).and_then(|n| u32::try_from(n).ok());
    let plain = || doc.themes.iter().filter(|t| color_id(t).is_none_or(|i| f64::from(i.scheme_enum) != CUSTOM_SCHEME));
    let of_theme = || plain().filter(|t| theme_id(t).map(|i| i.scheme_enum) == wanted);
    of_theme()
        .find(|t| wanted.is_some() && color_id(t).map(|i| i.scheme_enum) == wanted)
        .or_else(|| of_theme().next())
        .or_else(|| plain().next())
        .or_else(|| doc.themes.get(0))
        .map(|t| &**t)
}

/// The number a Quick Style matrix cell names, before any list is asked for it.
pub(crate) enum Picked {
    /// Matrix 0: the root style's cell.
    Root,
    /// A number that names no entry.
    Past,
    /// An entry, counting from 1.
    Number(usize),
}

/// An entry the matrix picked, or why there is none.
pub(crate) enum Found<'d, T> {
    /// Matrix 0: the root style's cell.
    Root,
    /// A number past the list, or an entry that names none: no entry.
    Past,
    /// The entry, and its number counting from 1.
    Entry(&'d T, usize),
}

pub(crate) fn length(emu: i64) -> Value {
    Value::Number(Quantity::new(emu as f64 / EMU_PER_INCH, Unit::DrawingDefault))
}

pub(crate) fn whole(n: u32) -> Value {
    Value::num(f64::from(n))
}

fn rgb(c: diacraft_color::Rgba) -> Rgb {
    Rgb { r: c.r, g: c.g, b: c.b }
}

/// A whole, non-negative cell value as an index; anything else is none.
fn index_of(x: f64) -> Option<usize> {
    (x.is_finite() && x >= 0.0 && x.fract() == 0.0 && x < 1.0e9).then_some(x as usize)
}

fn color_id(t: &Theme) -> Option<&SchemeId> {
    t.color_scheme_id.as_ref()
}

fn effect_id(t: &Theme) -> Option<&SchemeId> {
    t.effect_scheme_id.as_ref()
}

fn connector_id(t: &Theme) -> Option<&SchemeId> {
    t.connector_scheme_id.as_ref()
}

fn theme_id(t: &Theme) -> Option<&SchemeId> {
    t.theme_scheme_id.as_ref()
}

fn font_id(t: &Theme) -> Option<&SchemeId> {
    t.font_scheme_id.as_ref()
}

/// The part whose effect or connector lists answer: the part of the page's own theme (`ThemeIndex`) where it carries the number wanted, as a
/// page whose effects or connectors are another scheme's is kept (one part, under the theme's number,
/// with the lists chosen), else [`part_for`]'s answer. **Of several such parts the one that carries the page's colour scheme (`colours`) answers**:
/// a page's one part holds all it selects, and an entry that names a colour of the scheme takes that part's. The theme's own part and a
/// colour set's copy of it carry the same lists. One walk of the parts, as [`part_for`] makes.
fn lists_part(doc: &Document, theme: f64, colours: f64, number: f64, id: fn(&Theme) -> Option<&SchemeId>) -> Option<(&Theme, bool)> {
    let scheme = |n: f64| index_of(n).and_then(|n| u32::try_from(n).ok());
    let (theme, colours, wanted) = (scheme(theme), scheme(colours), scheme(number));
    let holds = |t: &Theme, id: fn(&Theme) -> Option<&SchemeId>, n: Option<u32>| n.is_some_and(|n| id(t).is_some_and(|i| i.scheme_enum == n));
    // A custom set's part is a copy of a theme's with colours of its own: its lists answer only where no other part holds them, so that an
    // entry that names a colour of the scheme does not take a set's colour on a page that does not select the set.
    let custom = |t: &Theme| color_id(t).is_some_and(|i| f64::from(i.scheme_enum) == CUSTOM_SCHEME);
    let (mut themed, mut first, mut first_custom, mut themed_custom) = (None, None, None, None);
    for part in doc.themes.iter().filter(|t| holds(t, id, wanted)) {
        match (holds(part, theme_id, theme), custom(part)) {
            (true, false) if holds(part, color_id, colours) => return Some((&**part, false)),
            (true, false) => themed.get_or_insert(&**part),
            (true, true) => themed_custom.get_or_insert(&**part),
            (false, false) => first.get_or_insert(&**part),
            (false, true) => first_custom.get_or_insert(&**part),
        };
    }
    match themed.or(themed_custom).or(first).or(first_custom) {
        Some(t) => Some((t, false)),
        None => doc.themes.get(0).map(|t| (&**t, true)),
    }
}

/// The part a scheme number selects: the first whose id has that `schemeEnum`; a number no part holds takes the first part,
/// and the flag says that it did.
fn part_for(doc: &Document, number: f64, id: fn(&Theme) -> Option<&SchemeId>) -> Option<(&Theme, bool)> {
    let wanted = index_of(number).and_then(|n| u32::try_from(n).ok());
    let found = wanted.and_then(|n| doc.themes.iter().find(|t| id(t).is_some_and(|i| i.scheme_enum == n)));
    match found {
        Some(t) => Some((&**t, false)),
        None => doc.themes.get(0).map(|t| (&**t, true)),
    }
}

impl<'d> Evaluator<'d, '_> {
    /// A number cell of the sheet, found along its masters and styles: 0 where none holds one.
    fn theme_number(&mut self, sheet: &SheetRef, name: &str) -> f64 {
        self.read_cell(sheet, &CellAddr::direct(name)).view.quantity().map_or(0.0, |q| q.stored)
    }

    /// Counts a fallback the theme batch says to warn of (`EvalStats::theme_fallbacks`).
    pub(crate) fn note_fallback(&mut self, happened: bool) {
        if happened {
            self.ctx.stats.theme_fallbacks = self.ctx.stats.theme_fallbacks.saturating_add(1);
        }
    }

    /// An entry number that names none: counted.
    fn past<'t, T>(&mut self) -> Out<Found<'t, T>> {
        self.note_fallback(true);
        Ok(Found::Past)
    }

    /// Whether the shape is one-dimensional: any of its ends is held (`IsShape1D`).
    fn is_one_dimensional(&mut self, sheet: &SheetRef) -> bool {
        if !matches!(sheet, SheetRef::Shape(_)) {
            return false;
        }
        ["BeginX", "BeginY", "EndX", "EndY"]
            .iter()
            .any(|cell| self.res.resolve(sheet, &CellAddr::direct(cell)).is_some_and(|r| r.formula.cell.is_some() || r.value.cell.is_some()))
    }

    /// The parts and the kind of shape a call on `sheet` reads. `None` where the file has no theme part at all. A
    /// custom colour scheme (65535) reads its colours from the master the cell names, and the theme's own where there is none
    /// Which is counted.
    pub(crate) fn select(&mut self, sheet: &SheetRef, cells: [f64; 5]) -> Out<Sel<'d>> {
        let doc: &'d Document = self.doc;
        if doc.themes.is_empty() {
            return Err(unsupported());
        }
        // Four scans of the part list, one for each scheme the call reads.
        if !self.steps(doc.themes.len().saturating_mul(4)) {
            return Err(spent());
        }
        let kind = self.theme_number(sheet, "QuickStyleType");
        let connector = match if kind.is_finite() { kind as i64 } else { 0 } {
            3 => true,
            1 | 2 => false,
            _ => self.is_one_dimensional(sheet),
        };
        let (colour, missed_colour, custom) = if cells[1] == CUSTOM_SCHEME {
            self.custom_part(sheet, cells[0])?
        } else {
            let (part, missed) = part_for(doc, cells[1], color_id).ok_or_else(unsupported)?;
            (part, missed, None)
        };
        let (theme, missed_theme) = part_for(doc, cells[0], theme_id).ok_or_else(unsupported)?;
        let (number, id): (f64, fn(&Theme) -> Option<&SchemeId>) = if connector { (cells[3], connector_id) } else { (cells[2], effect_id) };
        let (lists, missed_lists) = lists_part(doc, cells[0], cells[1], number, id).ok_or_else(unsupported)?;
        let (font, missed_font) = part_for(doc, cells[4], font_id).ok_or_else(unsupported)?;
        for missed in [missed_colour, missed_theme, missed_lists, missed_font] {
            self.note_fallback(missed);
        }
        Ok(Sel { sheet: sheet.clone(), colour, theme, lists, font, connector, custom })
    }

    /// For a colour scheme of 65535 on `sheet`: the part that stands for the set (the one numbered 65535 whose `schemeGUID` names the master the
    /// cell names), the theme's own part where there is none, whether the set is missing, and the set's master.
    fn custom_part(&mut self, sheet: &SheetRef, theme: f64) -> Out<(&'d Theme, bool, Option<u32>)> {
        let doc: &'d Document = self.doc;
        let master = self.custom_scheme_master(sheet);
        let mut part = None;
        if let Some(master) = master {
            if !self.steps(doc.themes.len()) {
                return Err(spent());
            }
            for t in doc.themes.iter() {
                let guid = color_id(t).filter(|i| f64::from(i.scheme_enum) == CUSTOM_SCHEME).and_then(|i| i.scheme_guid.as_deref());
                if guid.is_some_and(|g| self.master_named_or_unique(g) == Some(master)) {
                    part = Some(&**t);
                    break;
                }
            }
        }
        let part = part.or_else(|| own_colours(doc, theme)).ok_or_else(unsupported)?;
        Ok((part, master.is_none(), master))
    }

    /// The colour of a slot of the scheme that a custom set gives: the dark and light colours and the six accents.
    fn custom_slot(&mut self, sel: &Sel<'d>, slot: SchemeSlot) -> Option<Rgb> {
        let master = sel.custom?;
        let at = match slot {
            SchemeSlot::Dk1 => 0,
            SchemeSlot::Lt1 => 1,
            SchemeSlot::Accent1 => 2,
            SchemeSlot::Accent2 => 3,
            SchemeSlot::Accent3 => 4,
            SchemeSlot::Accent4 => 5,
            SchemeSlot::Accent5 => 6,
            SchemeSlot::Accent6 => 7,
            _ => return None,
        };
        self.master_colour(master, CUSTOM_COLOUR_ROWS.get(at)?)
    }

    /// The background of the colour scheme: the custom set's, else the part's.
    fn background(&mut self, sel: &Sel<'d>) -> Out<Rgb> {
        match sel.custom {
            Some(master) => self.master_colour(master, CUSTOM_COLOUR_ROWS[8]).ok_or_else(unsupported),
            None => sel.colour.entries.background.map(rgb).ok_or_else(unsupported),
        }
    }

    // ---- colours ---------------------------------------------------------------------------------------------------------

    /// A colour of the part's scheme by `Quick Style` colour number: 0 `dk1`, 1 `lt1`, 2 to 7 `accent1` to `accent6`, 8 the background, 100 to
    /// 106 the variant's colours (all the first on a monotone variant) and 200 to 206 the same with no monotone step.
    fn quick_colour(&mut self, sel: &Sel<'d>, number: f64) -> Out<Rgb> {
        if !number.is_finite() {
            return Err(unsupported());
        }
        match number.trunc() as i64 {
            n @ 0..=7 => match sel.custom {
                Some(master) => CUSTOM_COLOUR_ROWS.get(n as usize).and_then(|row| self.master_colour(master, row)).ok_or_else(unsupported),
                None => sel.colour.slot_colour(slot_of(n as usize)).map(rgb).ok_or_else(unsupported),
            },
            8 => self.background(sel),
            n @ 100..=106 => self.variant_colour(sel, (n - 100) as usize, true),
            n @ 200..=206 => self.variant_colour(sel, (n - 200) as usize, false),
            _ => Err(unsupported()),
        }
    }

    /// The colour `k` (0 to 6) of the variant `VariationColorIndex` picks; a monotone variant gives its first where `monotone_step` is set.
    fn variant_colour(&mut self, sel: &Sel<'d>, k: usize, monotone_step: bool) -> Out<Rgb> {
        // A custom set has one list of variant colours, its master's, and no monotone one.
        if let Some(master) = sel.custom {
            return CUSTOM_VARIANT_ROWS.get(k).and_then(|row| self.master_colour(master, row)).ok_or_else(unsupported);
        }
        let at = index_of(self.scheme_cell(&sel.sheet, "VariationColorIndex")).ok_or_else(unsupported)?;
        let variant = sel.colour.entries.colour_variants.get(at).and_then(Option::as_ref).ok_or_else(unsupported)?;
        let k = if variant.monotone && monotone_step { 0 } else { k };
        variant.colours.get(k).copied().flatten().map(rgb).ok_or_else(unsupported)
    }

    /// The colour a Quick Style colour cell picks, which stands for `phClr` in an entry.
    fn selected(&mut self, sel: &Sel<'d>, which: QColour) -> Out<Rgb> {
        let number = self.theme_number(&sel.sheet, which.cell());
        self.quick_colour(sel, number)
    }

    /// A colour of an entry with its modifiers, and the alpha they state (1 where none does). `phClr` is what `which` picks.
    pub(crate) fn resolve(&mut self, sel: &Sel<'d>, colour: &ThemeColour, which: QColour) -> Out<(Rgb, f64)> {
        if !self.steps(1 + colour.modifiers.len()) {
            return Err(spent());
        }
        let base = match colour.base {
            ThemeBase::Rgb(c) => rgb(c),
            ThemeBase::Slot(SchemeSlot::PhClr) => self.selected(sel, which)?,
            ThemeBase::Slot(slot) => match self.custom_slot(sel, slot) {
                Some(c) => c,
                None => sel.lists.slot_colour(slot).or_else(|| sel.colour.slot_colour(slot)).map(rgb).ok_or_else(unsupported)?,
            },
        };
        Ok(apply(base, &colour.modifiers))
    }

    /// The root style's cell of a property, or the no-theme table's colour for a colour property past its list.
    pub(crate) fn fallback(&mut self, p: P, root: bool) -> Out<Value> {
        if !root && let Some(name) = table_name(p) {
            return THEMEVAL_COLOURS.iter().find(|(n, _)| *n == name).map(|(_, c)| rgb_of(*c)).ok_or_else(unsupported);
        }
        let addr = root_cell(p).ok_or_else(unsupported)?;
        Ok(self.read_cell(&SheetRef::Style(0), &addr).view.clone())
    }

    // ---- entries ---------------------------------------------------------------------------------------------------------

    /// The number a Quick Style matrix cell names: 0 is the root style, 1 to 99 an entry counting from 1, and 100 to 103 read the first to
    /// fourth `vt:varStyle` of the variant `VariationStyleIndex` picks from the `ThemeIndex` part, whose number (`pick`) is the entry.
    /// `no_list` says that the list the number is for is empty, which answers no number but 0.
    pub(crate) fn matrix_number(&mut self, sel: &Sel<'d>, matrix: &str, pick: fn(&VarStyle) -> Option<u32>, no_list: bool) -> Out<Picked> {
        let m = self.theme_number(&sel.sheet, matrix);
        if !m.is_finite() {
            return Ok(Picked::Past);
        }
        Ok(match m.trunc() as i64 {
            0 => Picked::Root,
            _ if no_list => return Err(unsupported()),
            n @ 1..=99 => Picked::Number(n as usize),
            n @ 100..=103 => {
                let at = index_of(self.scheme_cell(&sel.sheet, "VariationStyleIndex")).ok_or_else(unsupported)?;
                let variant = sel.theme.entries.style_variants.get(at).and_then(Option::as_ref).ok_or_else(unsupported)?;
                let style = variant.styles.get((n - 100) as usize).ok_or_else(unsupported)?;
                match pick(style) {
                    Some(k) if k >= 1 => Picked::Number(k as usize),
                    _ => Picked::Past,
                }
            }
            _ => Picked::Past,
        })
    }

    /// The entry a Quick Style matrix cell picks from `list` (see [`Evaluator::matrix_number`]).
    fn entry<'t, T>(&mut self, sel: &Sel<'d>, matrix: &str, list: &'t [Option<T>], pick: fn(&VarStyle) -> Option<u32>) -> Out<Found<'t, T>> {
        let n = match self.matrix_number(sel, matrix, pick, list.is_empty())? {
            Picked::Root => return Ok(Found::Root),
            Picked::Past => return self.past(),
            Picked::Number(n) => n,
        };
        match list.get(n - 1) {
            None => self.past(),
            Some(None) => Err(unsupported()),
            Some(Some(e)) => Ok(Found::Entry(e, n)),
        }
    }

    fn fill_entry(&mut self, sel: &Sel<'d>) -> Out<Found<'d, FillEntry>> {
        let list: &'d [Option<FillEntry>] = &sel.lists.entries.lists(sel.connector).fills;
        self.entry(sel, "QuickStyleFillMatrix", list, |v| v.fill_idx)
    }

    fn line_entry(&mut self, sel: &Sel<'d>) -> Out<Found<'d, LineEntry>> {
        let list: &'d [Option<LineEntry>] = &sel.lists.entries.lists(sel.connector).lines;
        self.entry(sel, "QuickStyleLineMatrix", list, |v| v.line_idx)
    }

    pub(crate) fn effect_entry(&mut self, sel: &Sel<'d>) -> Out<Found<'d, EffectEntry>> {
        let list: &'d [Option<EffectEntry>] = &sel.lists.entries.lists(sel.connector).effects;
        self.entry(sel, "QuickStyleEffectsMatrix", list, |v| v.effect_idx)
    }

    // ---- the colours of a family -----------------------------------------------------------------------------------------

    /// A solid entry's colour, or the selected colour plain for any other kind of fill.
    fn fill_colour_of(&mut self, sel: &Sel<'d>, fill: Option<&FillEntry>, which: QColour) -> Out<(Rgb, f64)> {
        match fill {
            Some(FillEntry::Solid(c)) => self.resolve(sel, c, which),
            _ => Ok((self.selected(sel, which)?, 1.0)),
        }
    }

    /// `FillColor`, `LineColor`, `TextColor`, `ShadowColor` as the entry gives them, before the contrast step.
    fn base_colour(&mut self, sel: &Sel<'d>, p: P) -> Out<Value> {
        match p {
            P::FillColour => match self.fill_entry(sel)? {
                Found::Root => self.fallback(p, true),
                Found::Past => self.fallback(p, false),
                Found::Entry(e, _) => Ok(Value::Color(self.fill_colour_of(sel, Some(e), QColour::Fill)?.0)),
            },
            P::FillColour2 => match self.fill_entry(sel)? {
                Found::Root => self.fallback(p, true),
                Found::Past => self.fallback(p, false),
                Found::Entry(FillEntry::Solid(c), _) if c.base == ThemeBase::Slot(SchemeSlot::PhClr) => Ok(rgb_of(0x4D4D4D)),
                // A solid naming a colour gives that colour, plain (its modifiers are not applied, our reading).
                Found::Entry(FillEntry::Solid(c), _) => match c.base {
                    ThemeBase::Rgb(x) => Ok(Value::Color(rgb(x))),
                    ThemeBase::Slot(s) => {
                        self.custom_slot(sel, s).or_else(|| sel.lists.slot_colour(s).map(rgb)).map(Value::Color).ok_or_else(unsupported)
                    }
                },
                Found::Entry(e, _) => Ok(Value::Color(self.fill_colour_of(sel, Some(e), QColour::Fill)?.0)),
            },
            P::LineColour => match self.line_entry(sel)? {
                Found::Root => self.fallback(p, true),
                Found::Past => self.fallback(p, false),
                Found::Entry(e, _) => Ok(Value::Color(self.fill_colour_of(sel, e.fill.as_ref(), QColour::Line)?.0)),
            },
            P::TextColour => {
                let list: &'d [Option<diacraft_doc::FontProps>] = sel.lists.entries.fonts_for(sel.connector);
                match self.entry(sel, "QuickStyleFontMatrix", list, |v| v.font_idx)? {
                    Found::Root => self.fallback(p, true),
                    Found::Past => self.fallback(p, false),
                    Found::Entry(e, _) => match &e.colour {
                        Some(c) => Ok(Value::Color(self.resolve(sel, c, QColour::Font)?.0)),
                        None => Ok(Value::Color(self.selected(sel, QColour::Font)?)),
                    },
                }
            }
            P::ShadowColour => match self.effect_entry(sel)? {
                Found::Root => self.fallback(p, true),
                Found::Past => self.fallback(p, false),
                Found::Entry(e, _) => match &e.outer_shadow {
                    Some(s) => Ok(Value::Color(self.resolve(sel, &s.colour, QColour::Shadow)?.0)),
                    // No shadow: `#000000` (our rule). The oracle leaves the cell out, since files save another colour here.
                    None => {
                        self.ctx.no_shadow_touched = true;
                        Ok(rgb_of(0x000000))
                    }
                },
            },
            _ => Err(unsupported()),
        }
    }

    /// `TextColor`, `LineColor` and `FillColor` after the contrast step of `QuickStyleVariation`: bit 2, 4 or 8.
    fn stepped(&mut self, sel: &Sel<'d>, p: P) -> Out<Value> {
        let base = self.base_colour(sel, p)?;
        let Value::Color(c) = base else { return Ok(base) };
        let bit = match p {
            P::TextColour => 2,
            P::LineColour => 4,
            _ => 8,
        };
        let variation = self.theme_number(&sel.sheet, "QuickStyleVariation");
        if !variation.is_finite() || (variation.trunc() as i64) & bit == 0 {
            return Ok(base);
        }
        let background = self.background(sel)?;
        let light = |c: Rgb| to_hls(c).1;
        let (own, back) = (light(c), light(background));
        if (own - back).abs() >= CONTRAST_GAP {
            return Ok(base);
        }
        if back <= DARK_BACKGROUND_TOP {
            return Ok(Value::Color(Rgb { r: 255, g: 255, b: 255 }));
        }
        let candidates: &[P] = if bit == 2 { &[P::TextColour, P::FillColour, P::LineColour] } else { &[P::FillColour, P::LineColour] };
        let mut best = (-1, c);
        for q in candidates {
            if !self.steps(1) {
                return Err(spent());
            }
            if let Value::Color(x) = self.base_colour(sel, *q)? {
                let gap = (light(x) - own).abs();
                if gap > best.0 {
                    best = (gap, x);
                }
            }
        }
        Ok(Value::Color(best.1))
    }

    // ---- everything else -------------------------------------------------------------------------------------------------

    /// What the theme gives for property `p`: the whole.
    pub(crate) fn property(&mut self, sel: &Sel<'d>, p: P) -> Out<Value> {
        match p {
            P::Slot(n) => self.slot(sel, n),
            P::VariantColour(k) => self.variant_colour(sel, usize::from(k), false).map(Value::Color),
            P::TextColour | P::FillColour | P::LineColour => self.stepped(sel, p),
            P::FillColour2 | P::ShadowColour => self.base_colour(sel, p),
            P::Stop { line, n, what } => self.stop(sel, p, line, usize::from(n), what),
            P::LineWeight
            | P::LineCap
            | P::LineCompound
            | P::LinePattern
            | P::LineRounding
            | P::LineBegin
            | P::LineBeginSize
            | P::LineEnd
            | P::LineEndSize
            | P::LineTrans
            | P::LineGradEnabled
            | P::LineGradDir
            | P::LineGradAngle => self.line_property(sel, p),
            P::FillPattern | P::FillTrans | P::FillTransBkgnd | P::FillGradEnabled | P::FillGradDir | P::FillGradAngle | P::RotateGradient => {
                self.fill_property(sel, p)
            }
            P::ShadowPattern | P::ShadowStyle | P::ShadowTrans | P::ShadowX | P::ShadowY | P::ShadowMag | P::ShadowDir | P::ShadowBlur => {
                self.shadow_property(sel, p)
            }
            P::LatinFont => sel.font.minor_font.as_deref().map(Value::text).ok_or_else(unsupported),
            P::TextStyle => self.text_style(sel, p),
            P::Effect(effect) => self.effect_property(sel, p, effect),
            P::Other => Err(unsupported()),
        }
    }

    /// `Dark`, `Light`, `AccentColor`... `BackgroundColor`: the slot of the colour scheme's part.
    fn slot(&mut self, sel: &Sel<'d>, n: u8) -> Out<Value> {
        self.quick_colour(sel, f64::from(n)).map(Value::Color)
    }

    fn text_style(&mut self, sel: &Sel<'d>, p: P) -> Out<Value> {
        let list: &'d [Option<diacraft_doc::FontProps>] = sel.lists.entries.fonts_for(sel.connector);
        match self.entry(sel, "QuickStyleFontMatrix", list, |v| v.font_idx)? {
            Found::Root => self.fallback(p, true),
            Found::Past => self.fallback(p, false),
            Found::Entry(e, _) => e.style.map(whole).map_or_else(|| self.fallback(p, true), Ok),
        }
    }

    /// The alpha an entry's colour states, as a transparency: 0 where it states none.
    pub(crate) fn transparency(alpha: f64) -> Value {
        Value::num((1.0 - alpha).clamp(0.0, 1.0))
    }

    fn line_property(&mut self, sel: &Sel<'d>, p: P) -> Out<Value> {
        let (entry, n) = match self.line_entry(sel)? {
            Found::Root => return self.fallback(p, true),
            Found::Past => return self.fallback(p, false),
            Found::Entry(e, n) => (e, n),
        };
        match p {
            P::LineWeight => entry.width_emu.map_or_else(|| self.fallback(p, true), |w| Ok(length(w))),
            P::LineCap => match entry.cap.as_deref() {
                Some("rnd") => Ok(Value::num(0.0)),
                Some("flat") => Ok(Value::num(1.0)),
                Some("sq") => Ok(Value::num(2.0)),
                _ => self.fallback(p, true),
            },
            P::LineCompound => match entry.compound.as_deref() {
                Some("sng") => Ok(Value::num(0.0)),
                Some("dbl") => Ok(Value::num(1.0)),
                Some("thickThin") => Ok(Value::num(2.0)),
                Some("thinThick") => Ok(Value::num(3.0)),
                Some("tri") => Ok(Value::num(4.0)),
                _ => self.fallback(p, true),
            },
            P::LineTrans => match &entry.fill {
                Some(FillEntry::Solid(c)) => Ok(Self::transparency(self.resolve(sel, c, QColour::Line)?.1)),
                _ => Ok(Value::num(0.0)),
            },
            P::LineGradEnabled | P::LineGradDir | P::LineGradAngle => self.gradient_property(p, entry.fill.as_ref()),
            _ => self.line_ex_property(sel, p, entry, n),
        }
    }

    /// What a `vt:lineEx` says: the pattern, the rounding and the line ends. The list runs one ahead of the lines: the entry numbered `n`
    /// reads position `n + 1` counting from 1.
    fn line_ex_property(&mut self, sel: &Sel<'d>, p: P, entry: &LineEntry, n: usize) -> Out<Value> {
        let ex: Option<&LineEx> = sel.lists.entries.line_ex_for(sel.connector).get(n).and_then(Option::as_ref);
        let dash = || match entry.dash.as_deref() {
            Some("sysDash") => 9,
            Some("sysDot") => 10,
            Some("dash") => 2,
            _ => 1,
        };
        let value = match (p, ex) {
            (P::LinePattern, Some(LineEx { pattern: Some(x), .. })) => Some(*x),
            // A theme with no `pattern` maps four dash names to numbers and any other to solid.
            (P::LinePattern, _) => Some(dash()),
            (_, None) => return Err(unsupported()),
            (P::LineBegin, Some(e)) => e.start,
            (P::LineBeginSize, Some(e)) => e.start_size,
            (P::LineEnd, Some(e)) => e.end,
            (P::LineEndSize, Some(e)) => e.end_size,
            (P::LineRounding, Some(e)) => return e.rounding_emu.map_or_else(|| self.fallback(p, true), |r| Ok(length(r))),
            _ => None,
        };
        value.map_or_else(|| self.fallback(p, true), |x| Ok(whole(x)))
    }

    /// The direction and angle of a gradient entry (`FillGradientDir`, `FillGradientAngle`), and whether there is one (a path
    /// gradient's origin by its focus).
    fn gradient_property(&mut self, p: P, fill: Option<&FillEntry>) -> Out<Value> {
        let gradient: Option<&GradientEntry> = if let Some(FillEntry::Gradient(g)) = fill { Some(g) } else { None };
        match (p, gradient) {
            (P::FillGradEnabled | P::LineGradEnabled, g) => Ok(Value::num(if g.is_some() { 1.0 } else { 0.0 })),
            (_, None) => self.fallback(p, true),
            (P::FillGradDir | P::LineGradDir, Some(g)) => Ok(Value::num(f64::from(gradient_direction(g.kind)))),
            (P::FillGradAngle | P::LineGradAngle, Some(g)) => match g.kind {
                // `a:lin`'s angle is the cell's, in the same degrees.
                GradientKind::Linear { degrees } => Ok(Value::Number(Quantity::new(degrees.to_radians(), Unit::AngleDefault))),
                _ => Ok(Value::Number(Quantity::new(0.0, Unit::AngleDefault))),
            },
            (P::RotateGradient, Some(g)) => g.rotate_with_shape.map_or_else(|| self.fallback(p, true), |b| Ok(Value::num(if b { 1.0 } else { 0.0 }))),
            _ => Err(unsupported()),
        }
    }

    fn fill_property(&mut self, sel: &Sel<'d>, p: P) -> Out<Value> {
        let (entry, n) = match self.fill_entry(sel)? {
            Found::Root => return self.fallback(p, true),
            Found::Past => return self.fallback(p, false),
            Found::Entry(e, n) => (e, n),
        };
        match p {
            P::FillPattern => {
                // A `noFill` entry paints as pattern 0; the others read `vt:fillProps` at the same number.
                if matches!(entry, FillEntry::NoFill) {
                    return Ok(Value::num(0.0));
                }
                let props = sel.lists.entries.fill_props.get(n - 1).and_then(Option::as_ref).ok_or_else(unsupported)?;
                props.pattern.map_or_else(|| self.fallback(p, true), |x| Ok(whole(x)))
            }
            // `FillBkgndTrans` answers as `FillForegndTrans` does: both read the alpha of the entry the fill matrix picks.
            P::FillTrans | P::FillTransBkgnd => match entry {
                FillEntry::Solid(c) => Ok(Self::transparency(self.resolve(sel, c, QColour::Fill)?.1)),
                _ => Ok(Value::num(0.0)),
            },
            _ => self.gradient_property(p, Some(entry)),
        }
    }

    fn shadow_property(&mut self, sel: &Sel<'d>, p: P) -> Out<Value> {
        let entry = match self.effect_entry(sel)? {
            Found::Root => return self.fallback(p, true),
            Found::Past => return self.fallback(p, false),
            Found::Entry(e, _) => e,
        };
        let Some(shadow) = &entry.outer_shadow else {
            // No shadow: the pattern is 0, and the rest is the root's. Files save other answers here, so the oracle
            // leaves the cell out; the entry decides that, and not the value saved.
            self.ctx.no_shadow_touched = true;
            return if p == P::ShadowPattern { Ok(Value::num(0.0)) } else { self.fallback(p, true) };
        };
        let bearing = (shadow.dir as f64 / DIR_PER_DEGREE).to_radians();
        let inches = |emu: i64| emu as f64 / EMU_PER_INCH;
        let inch = |x: f64| Ok(Value::Number(Quantity::new(x, Unit::DrawingDefault)));
        let oblique = oblique_shadow(shadow);
        match p {
            P::ShadowPattern => Ok(Value::num(1.0)),
            // A skew or a vertical scale makes it an oblique shadow; anything else is a simple one, scaled by `sx`.
            P::ShadowStyle => Ok(Value::num(if oblique.is_some() { 2.0 } else { 1.0 })),
            P::ShadowTrans => Ok(Self::transparency(self.resolve(sel, &shadow.colour, QColour::Shadow)?.1)),
            // The offset is the distance along the bearing, with y up: a bearing of 90 degrees moves the shadow down.
            P::ShadowX => inch(inches(shadow.dist_emu) * bearing.cos()),
            P::ShadowY => inch(-inches(shadow.dist_emu) * bearing.sin()),
            P::ShadowBlur => inch(inches(shadow.blur_emu)),
            P::ShadowMag => Ok(Value::num(oblique.map_or(shadow.scale_x, |(scale, _)| scale))),
            P::ShadowDir => match oblique {
                Some((_, angle)) => Ok(Value::Number(Quantity::new(angle, Unit::AngleDefault))),
                None => self.fallback(p, true),
            },
            _ => self.fallback(p, true),
        }
    }

    /// The colour, transparency or position of a stop of a themed gradient: the entry's `n`th stop. A row past the list, and an entry that is
    /// no gradient, have no stop: the colour is `#N/A`, which a renderer reads as a row with no colour (project rule), and the
    /// transparency and the position are the root style's cell ([`Evaluator::no_such_stop`]).
    fn stop(&mut self, sel: &Sel<'d>, p: P, line: bool, n: usize, what: StopWhat) -> Out<Value> {
        let (fill, which) = if line {
            match self.line_entry(sel)? {
                Found::Root => return self.fallback(p, true),
                Found::Past => return self.fallback(p, false),
                Found::Entry(e, _) => (e.fill.as_ref(), QColour::Line),
            }
        } else {
            match self.fill_entry(sel)? {
                Found::Root => return self.fallback(p, true),
                Found::Past => return self.fallback(p, false),
                Found::Entry(e, _) => (Some(e), QColour::Fill),
            }
        };
        let Some(FillEntry::Gradient(g)) = fill else { return self.no_such_stop(p, what) };
        let Some(stop) = g.stops.get(n) else { return self.no_such_stop(p, what) };
        match what {
            StopWhat::Position => Ok(Value::num(stop.pos)),
            StopWhat::Transparency => Ok(Self::transparency(self.resolve(sel, &stop.colour, which)?.1)),
            StopWhat::Colour => Ok(Value::Color(self.resolve(sel, &stop.colour, which)?.0)),
        }
    }

    /// A stop row whose entry has no such stop (the entry is no gradient, or the row is past its list). The transparency and the position take the
    /// root style's cell (371 and 297 cells saved 0, the root's, where the call gave an error); the colour stays `#N/A`, which the
    /// renderer reads as a row with no colour and drops, and which no sample holds a value for (a stop colour under a theme holds
    /// `Themed`).
    fn no_such_stop(&mut self, p: P, what: StopWhat) -> Out<Value> {
        match what {
            StopWhat::Colour => Err(Value::Error(CellError::Na)),
            StopWhat::Transparency | StopWhat::Position => self.fallback(p, true),
        }
    }

    // ---- THEMECBV and THEMEPROP ----------------------------------------------------------------------------------------

    /// `THEMECBV(color, stop)`: the modifiers of the `stop`th stop (counting from 1) of the fill entry the matrix picks, applied to `color`; the
    /// colour as it is where the entry is no gradient, the stop has no modifiers or is past the list.
    pub(crate) fn stop_modifiers(&mut self, sel: &Sel<'d>, colour: Rgb, stop: usize) -> Out<Rgb> {
        let found = self.fill_entry(sel)?;
        let Found::Entry(FillEntry::Gradient(g), _) = found else { return Ok(colour) };
        let Some(s) = stop.checked_sub(1).and_then(|i| g.stops.get(i)) else { return Ok(colour) };
        if !self.steps(1 + s.colour.modifiers.len()) {
            return Err(spent());
        }
        let mods: Vec<ColorTransform> = s.colour.modifiers.clone();
        Ok(apply(colour, &mods).0)
    }

    /// `THEMEPROP("Embellishment")`: the sheet's `EmbellishmentIndex` where it is not 0, else the `embellishment` of the style variant that
    /// `VariationStyleIndex` picks.
    pub(crate) fn embellishment(&mut self, sel: &Sel<'d>) -> Out<Value> {
        let own = self.scheme_cell(&sel.sheet, "EmbellishmentIndex");
        if own != 0.0 {
            return Ok(Value::num(own));
        }
        let at = index_of(self.scheme_cell(&sel.sheet, "VariationStyleIndex")).ok_or_else(unsupported)?;
        let variant = sel.lists.entries.style_variants.get(at).and_then(Option::as_ref).ok_or_else(unsupported)?;
        variant.embellishment.map(whole).ok_or_else(unsupported)
    }

    /// `THEMEPROP("Multiformat")`: 1 where the variant `VariationColorIndex` picks is not `monotone`, which is also where it states none (M1
    ///); 0 where it is (our reasoning).
    pub(crate) fn multiformat(&mut self, sel: &Sel<'d>) -> Out<Value> {
        if sel.custom.is_some() {
            return Ok(Value::num(1.0));
        }
        let at = index_of(self.scheme_cell(&sel.sheet, "VariationColorIndex")).ok_or_else(unsupported)?;
        let variant = sel.colour.entries.colour_variants.get(at).and_then(Option::as_ref).ok_or_else(unsupported)?;
        Ok(Value::num(if variant.monotone { 0.0 } else { 1.0 }))
    }

    /// A `Quick Style` value as the property (`THEMEVAL(101)`): the colour it names, with no entry's modifiers.
    pub(crate) fn quick_property(&mut self, sel: &Sel<'d>, number: f64) -> Out<Value> {
        self.quick_colour(sel, number).map(Value::Color)
    }
}

/// The scale and the angle (radians, clockwise from straight up) of the oblique shadow a theme shadow is, or `None` for a simple one.
/// A shadow with a horizontal skew `kx` or a vertical scale `sy` other than identity is oblique: with `k` the skew taken in radians and `s` the
/// scale as a share, the scale is √(k² + s²) and the angle −atan2(k, s). Drawn by the oblique shear, the shadow then stands at
/// `s` of the shape's height and its top leans `k` of that height to the left: the skew read in radians, not through its tangent.
/// `ky` and `sx` alone leave a simple shadow, and so does a skew or a scale that is no finite number.
pub(crate) fn oblique_shadow(shadow: &ShadowEntry) -> Option<(f64, f64)> {
    if shadow.skew_x == 0 && (shadow.scale_y - 1.0).abs() <= f64::EPSILON {
        return None;
    }
    let k = (shadow.skew_x as f64 / DIR_PER_DEGREE).to_radians();
    let s = shadow.scale_y;
    let (scale, angle) = (k.hypot(s), -k.atan2(s));
    (scale.is_finite() && angle.is_finite()).then_some((scale, angle))
}

/// The radial origins in its table's order, each with where it sits in the box from its top-left corner, in 100000ths of the box's
/// width and height (x right, y down): bottom-right, bottom-left, centre, middle of the bottom edge, middle of the top edge, top-right, top-left.
const RADIAL_ORIGINS: [(u8, i128, i128); 7] =
    [(1, 100_000, 100_000), (2, 0, 100_000), (3, 50_000, 50_000), (4, 50_000, 100_000), (5, 50_000, 0), (6, 100_000, 0), (7, 0, 0)];

/// The rectangular origins in its table's order: bottom-right, bottom-left, centre, top-right, top-left.
const RECTANGULAR_ORIGINS: [(u8, i128, i128); 5] = [(8, 100_000, 100_000), (9, 0, 100_000), (10, 50_000, 50_000), (11, 100_000, 0), (12, 0, 0)];

/// `FillGradientDir` (or `LineGradientDir`) of a theme gradient's kind: 0 for `a:lin` and for an entry that
/// states neither, 13 for a `shape` path, and for `circle` and `rect` the radial or rectangular origin nearest to the focus of `a:fillToRect`
/// (the centre where the part has none).
pub(crate) fn gradient_direction(kind: GradientKind) -> u8 {
    match kind {
        GradientKind::Linear { .. } | GradientKind::Unstated => 0,
        GradientKind::Circle { focus } => nearest_origin(&RADIAL_ORIGINS, focus.unwrap_or_default()).unwrap_or(3),
        GradientKind::Rect { focus } => nearest_origin(&RECTANGULAR_ORIGINS, focus.unwrap_or_default()).unwrap_or(10),
        GradientKind::Shape { .. } => 13,
    }
}

/// The direction of the origin in `origins` nearest to the focus of `rect`. Distances are squared and in 200000ths of the box,
/// whole numbers, so a tie is exact: a focus as near to several origins takes the centre if it is one of them, else the first in the table's order
/// A square past what an `i128` holds saturates, which only a focus far outside the box reaches. `None` where `origins` is empty.
pub(crate) fn nearest_origin(origins: &[(u8, i128, i128)], rect: FillToRect) -> Option<u8> {
    const CENTRE: i128 = 50_000;
    let (fx, fy) = rect.focus();
    let distance = |ox: i128, oy: i128| {
        let (dx, dy) = (fx.saturating_sub(ox.saturating_mul(2)), fy.saturating_sub(oy.saturating_mul(2)));
        dx.saturating_mul(dx).saturating_add(dy.saturating_mul(dy))
    };
    let mut best: Option<(u8, i128, bool)> = None;
    for &(dir, ox, oy) in origins {
        let d = distance(ox, oy);
        let centre = ox == CENTRE && oy == CENTRE;
        best = match best {
            Some((_, bd, _)) if d < bd => Some((dir, d, centre)),
            Some((_, bd, false)) if d == bd && centre => Some((dir, d, centre)),
            None => Some((dir, d, centre)),
            kept => kept,
        };
    }
    best.map(|(dir, _, _)| dir)
}

/// The slot of a colour scheme that `Quick Style` colour 0 to 7 names: `dk1`, `lt1`, `accent1` to `accent6`.
fn slot_of(n: usize) -> SchemeSlot {
    match n {
        0 => SchemeSlot::Dk1,
        1 => SchemeSlot::Lt1,
        2 => SchemeSlot::Accent1,
        3 => SchemeSlot::Accent2,
        4 => SchemeSlot::Accent3,
        5 => SchemeSlot::Accent4,
        6 => SchemeSlot::Accent5,
        _ => SchemeSlot::Accent6,
    }
}
