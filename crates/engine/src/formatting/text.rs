//! `text.format`: the Character and Paragraph rows of a shape's text and the text block's `VerticalAlign`.
//!
//! **What each parameter writes**, in a row of the shape's own `Character` or `Paragraph` section (a local row holds the
//! cells it names, and the rest of the row is the master's and the styles'):
//!
//! | Parameter | Cell |
//! |---|---|
//! | `font` | `Character` `Font`: the face's `NameU`; a face the document's font table lacks is added to it |
//! | `size` | `Size`, the points over 72 in inches on paper |
//! | `bold`, `italic`, `underline` | bits 1, 2 and 4 of `Style`, one at a time, the others kept |
//! | `strike` | `Strikethru` 1 or 0 |
//! | `color` | `Color` as `RGB(r,g,b)` with its hex; a theme colour as `THEMEGUARD(THEMEVAL("AccentColor2"))` with the colour it works out to; default as the call `THEMEVAL()` |
//! | `align` | `Paragraph` `HorzAlign`: left 0, center 1, right 2, justify 3, distributed 4 |
//! | `valign` | the shape's `VerticalAlign`: top 0, middle 1, bottom 2 |
//! | `bullet` | `Paragraph` `Bullet`: 0 none, 1 to 7 the marks of the table; a paragraph with no indent is given the hanging form a bulleted one has in files |
//! | `indent` | `Paragraph` `IndLeft`: to the next multiple of a quarter inch up or down, from 0 to 100 inches |
//! | `case` | `Character` `Case`: normal 0, all capitals 1, initial capitals 2, and small capitals as bit 8 of `Style`; the text is not rewritten |
//! | `direction` | `Paragraph` `Flags`: left to right 0, right to left 1 |
//! | `vertical` | the shape's `TextDirection`: across 0, down 1 |
//!
//! Our rule, from the files' own form: a bullet put on a paragraph whose `IndLeft` and `IndFirst` are both 0 also
//! writes `IndLeft` 0.25 and `IndFirst` -0.25 inch, so that the bullet stands at the margin and every line of the text at a quarter inch, as the bulleted
//! paragraphs of files do; a bullet taken off a paragraph that has exactly that form takes it away again; a paragraph with any other indent keeps it.
//!
//! Our rule: no source gives the step: Increase Indent moves `IndLeft` to the next multiple of 0.25 inch above it,
//! Decrease Indent to the next below it, no lower than 0; an indent of 100 inches or more is not increased. Each paragraph moves from its own.
//!
//! Change Case is the dialog's Case box: one of normal, all capitals, initial capitals and small capitals, so
//! choosing one clears the others (`Case` and bit 8 of `Style`). It changes how the letters show and never the stored text.
//!
//! **Whole text or a range.** Without a range, every row the text names (every `cp` for the Character cells, every `pp` for the Paragraph cells),
//! or row 0 when it names none or the shape has no text, is changed: a shape with no text is formatted for the text typed in it next. With a range
//! `start..end` of the shape's characters (counted as `shape.set_text` counts them), only those characters change, and the runs and paragraphs
//! they start or end in are split to give them rows of their own (`runs.rs`). A range holds characters only: a point formats
//! no run, and a paragraph's `align` takes the paragraph the point is in.
//!
//! **A split writes the rows** (see `runs.rs` for the two cases of numbering): every row the text names is a local row of the shape
//! afterwards, in text order when nothing a master or a style holds could be mistaken for it. A row that stays where it is, is not in the range
//! and is local already is left as it is; a row in the range that stays is changed in place; every other row (new, moved, or one a style supplies)
//! is written whole, as a copy of the cells its run's row resolves to with the change. **A row so written past the first holds every cell of
//! ** (`diacraft_doc::root_text::row_cells`): a cell the copy lacks is given the value the renderer assumes, since a reader of
//! the file takes nothing for a row of `IX` 1 or more from the styles.
//!
//! Our rule: a face is looked up in the font table by its name, exactly and then in any case, and the table's spelling is what `Font`
//! holds; a face not in it is added with its name alone (`NameU` is the only attribute MS-VSDX requires). `AsianFont` and
//! `ComplexScriptFont` are left alone: a letter of those scripts reads its own cell.
//!
//! Our rule: a bit that is already as asked, in a `Style` or `Strikethru` that holds a plain number, is not written. A `Style` that is
//! the theme's marker (`THEMEVAL()`) and that the theme cannot answer reads as 0 for the bits kept, so that bold on it writes 1.
//!
//! **Cost.** A text of many runs is formatted in time that grows with the runs and not with their square: the rows of a section are found once for a
//! command and held by `IX`, the cells planned for a shape are found by address, and the rows a split names are held in sets.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::cells_of;
use diacraft_doc::{
    Cell, CellAddr, CellName, Document, EffectiveRow, FaceName, FormulaSlot, Reading, Resolver, RowKey, SectionKey, ShapeRef, SheetRef, Text,
    TextPart, Value,
};
use diacraft_sort::SharedSort as _;

use super::look::{Align, Case, Direction, Indent, Reader, SMALL_CAPS_BIT, VAlign, Val, eval_ctx, row_addr, text_of};
use super::quick::plan_scheme;
use super::runs::{Alloc, Kind, MAX_NAMED_ROWS, number_rows_in_text_order, paragraph_bounds, plan as split, rows_named, too_many_rows};
use super::settings::{
    BulletSize, LineSpacing, MARGIN_CELLS, MAX_BULLET_CHARS, MAX_SCALE_PERCENT, MAX_SPACING_POINTS, MAX_TAB_STOPS, MAX_TEXT_INCHES,
    MIN_SCALE_PERCENT, Position, TabSlots, TabStop, apply_slots, check_in, check_shares, own_tabs, read_row_stops, read_stops, same_place,
    sorted_stops, tab_rows,
};
use super::shape_cells::{Paint, parse_paint};
use super::{Edits, MAX_FACE_NAMES, New, Rgb, holds_row, holds_words, tab_targets, text_targets};
use crate::draw::{Problem, require_shape, shape_mut, shown_parts};
use crate::theme::{ThemePick, follow_page_theme_refs, pick_colour, selection_of};

/// The most a size may be, in points.
pub const MAX_SIZE_POINTS: f64 = 1_000.0;

/// The highest `Bullet` there is a mark for.
pub const MAX_BULLET: u8 = 7;

/// The step of Decrease Indent and Increase Indent, in paper inches.
pub(crate) const INDENT_STEP: f64 = 0.25;
/// The most an indent step takes `IndLeft` to, in paper inches.
pub(crate) const MAX_INDENT: f64 = 100.0;
/// The indents of a bulleted paragraph in files, in paper inches: the text at a quarter inch, the first line back at the margin.
const HANG: f64 = 0.25;

/// The colour of text: a colour, a colour of the page's theme (which follows the theme), or the theme's own colour for text (Use Default).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextPaint {
    Colour(Rgb),
    Theme(ThemePick),
    Default,
}

impl TextPaint {
    /// The paint a command's `color` names: `#RRGGBB`, `theme:accent2` (with a tint, `theme:accent2:40`) or `default`; there is no `none` for text.
    pub fn parse(text: &str) -> Result<TextPaint, Problem> {
        match parse_paint(text, "color", false)? {
            Paint::Colour(rgb) => Ok(TextPaint::Colour(rgb)),
            Paint::Theme(pick) => Ok(TextPaint::Theme(pick)),
            Paint::Default => Ok(TextPaint::Default),
            Paint::None => Err(Problem::bad("`color` takes no `none`: a text has a colour")),
        }
    }

    fn is_themed(self) -> bool {
        !matches!(self, TextPaint::Colour(_))
    }
}

/// What `text.format` sets; a field left `None` is left alone.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextFormat {
    pub font: Option<String>,
    /// Points.
    pub size: Option<f64>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub underline: Option<bool>,
    pub strike: Option<bool>,
    pub color: Option<TextPaint>,
    pub align: Option<Align>,
    pub valign: Option<VAlign>,
    /// The bullet of the paragraphs: 0 for none, 1 to 7 the marks of `Bullet`.
    pub bullet: Option<u8>,
    /// A step of Decrease Indent or Increase Indent on the paragraphs.
    pub indent: Option<Indent>,
    /// How the letters are shown: Change Case.
    pub case: Option<Case>,
    /// The reading direction of the paragraphs (`Flags`).
    pub direction: Option<Direction>,
    /// Whether the text runs down the block (`TextDirection`).
    pub vertical: Option<bool>,
    /// Where the runs sit against the baseline (`Pos`).
    pub position: Option<Position>,
    /// The language of the runs (`LangID`): a well-formed tag, written in its canonical case.
    pub language: Option<String>,
    /// How see-through the runs' colour is (`ColorTrans`), in percent from 0 to 100.
    pub transparency: Option<f64>,
    /// How wide the glyphs are (`FontScale`), in percent from 1 to 600.
    pub scale: Option<f64>,
    /// The space added between letters (`Letterspace`), in points from -1584 to 1584: negative condenses.
    pub spacing: Option<f64>,
    /// The paragraphs' indents (`IndLeft`, `IndRight`, `IndFirst`), in paper inches: set to these, where `indent` steps.
    pub ind_left: Option<f64>,
    pub ind_right: Option<f64>,
    pub ind_first: Option<f64>,
    /// The space before and after the paragraphs (`SpBefore`, `SpAfter`), in points.
    pub space_before: Option<f64>,
    pub space_after: Option<f64>,
    /// The space between the lines of the paragraphs (`SpLine`).
    pub line: Option<LineSpacing>,
    /// The characters of a custom bullet (`BulletStr`); empty is the table's mark.
    pub bullet_chars: Option<String>,
    /// The size of the bullets (`BulletFontSize`).
    pub bullet_size: Option<BulletSize>,
    /// Where the text after a bullet starts (`TextPosAfterBullet`), in paper inches.
    pub text_position: Option<f64>,
    /// The tab stops of the whole text, replacing the stops it has: **one `Tabs` row, the first its text names, which every paragraph names**, and for a
    /// group **the group itself and every shape inside it**.
    pub tabs: Option<Vec<TabStop>>,
    /// Stops each shape gains beside those its own `Tabs` rows hold, a stop at a place a row holds taking that stop's place; for a group, its own stops and these
    /// are the whole list of the group and every shape inside it. Not with `tabs`.
    pub tabs_add: Option<Vec<TabStop>>,
    /// **The slot change of the dialog's list**: the stops the Tabs tab opened with and the stops at OK. Each shape takes `to`'s stop in each slot where
    /// `to` differs from `from` or has a stop `from` had not, loses the stop of each slot past `to`'s end that `from` had, and keeps its own stop in every other slot; a group takes it itself and gives it to every shape
    /// inside it. A text with several `Tabs` rows is read at the first row it names, and keeps one row afterwards. Not with `tabs` or `tabs_add`.
    pub tabs_slots: Option<TabSlots>,
    /// The distance between the default tab stops (`DefaultTabStop`), in paper inches.
    pub default_tab: Option<f64>,
    /// The block's margins (`LeftMargin`, `RightMargin`, `TopMargin`, `BottomMargin`), in points.
    pub margins: [Option<f64>; 4],
}

impl TextFormat {
    /// Whether it sets a cell of a `Character` row.
    fn character(&self) -> bool {
        self.case.is_some()
            || self.font.is_some()
            || self.size.is_some()
            || self.bold.is_some()
            || self.italic.is_some()
            || self.underline.is_some()
            || self.strike.is_some()
            || self.color.is_some()
            || self.position.is_some()
            || self.language.is_some()
            || self.transparency.is_some()
            || self.scale.is_some()
            || self.spacing.is_some()
    }

    /// Whether it sets a cell of a `Paragraph` row.
    fn paragraph(&self) -> bool {
        self.align.is_some()
            || self.bullet.is_some()
            || self.indent.is_some()
            || self.direction.is_some()
            || self.ind_left.is_some()
            || self.ind_right.is_some()
            || self.ind_first.is_some()
            || self.space_before.is_some()
            || self.space_after.is_some()
            || self.line.is_some()
            || self.bullet_chars.is_some()
            || self.bullet_size.is_some()
            || self.text_position.is_some()
    }

    /// Whether it sets a cell of the text block, directly under the shape.
    fn block(&self) -> bool {
        self.valign.is_some() || self.vertical.is_some() || self.default_tab.is_some() || self.margins.iter().any(Option::is_some)
    }

    /// Whether it sets nothing.
    pub fn is_empty(&self) -> bool {
        !self.character() && !self.paragraph() && !self.block() && self.tabs.is_none() && self.tabs_add.is_none() && self.tabs_slots.is_none()
    }

    /// The face's name as it will be written: trimmed, and one a font table can hold.
    fn face(&self) -> Result<Option<String>, Problem> {
        let Some(name) = self.font.as_deref() else { return Ok(None) };
        let name = name.trim();
        diacraft_doc::check_text(name).map_err(|problem| Problem::bad(format!("`font` {problem}")))?;
        if name.chars().any(|c| matches!(c, '\u{fffe}' | '\u{ffff}')) {
            return Err(Problem::bad("`font` must not contain U+FFFE or U+FFFF"));
        }
        Ok(Some(name.to_owned()))
    }

    fn check(&self) -> Result<(), Problem> {
        if let Some(size) = self.size
            && !(size.is_finite() && size > 0.0 && size <= MAX_SIZE_POINTS)
        {
            return Err(Problem::bad(format!("`size` must be more than 0 and at most {MAX_SIZE_POINTS} points")));
        }
        if let Some(bullet) = self.bullet
            && bullet > MAX_BULLET
        {
            return Err(Problem::bad(format!("`bullet` must be from 0 to {MAX_BULLET}: 0 is none and 1 to {MAX_BULLET} are the marks of the table")));
        }
        if self.indent.is_some() && self.ind_left.is_some() {
            return Err(Problem::bad("give `indent` (a step) or `ind_left` (an indent), not both"));
        }
        check_in("transparency", self.transparency, 0.0, 100.0, "percent")?;
        check_in("scale", self.scale, MIN_SCALE_PERCENT, MAX_SCALE_PERCENT, "percent")?;
        check_in("spacing", self.spacing, -MAX_SPACING_POINTS, MAX_SPACING_POINTS, "points")?;
        for (name, value) in [("ind_left", self.ind_left), ("ind_right", self.ind_right), ("ind_first", self.ind_first)] {
            check_in(name, value, -MAX_TEXT_INCHES, MAX_TEXT_INCHES, "inches")?;
        }
        let points = MAX_TEXT_INCHES * 72.0;
        for (name, value) in [("space_before", self.space_before), ("space_after", self.space_after)] {
            check_in(name, value, 0.0, points, "points")?;
        }
        for (name, value) in ["margin_left", "margin_right", "margin_top", "margin_bottom"].into_iter().zip(self.margins) {
            check_in(name, value, 0.0, points, "points")?;
        }
        check_in("text_position", self.text_position, 0.0, MAX_TEXT_INCHES, "inches")?;
        if let Some(step) = self.default_tab
            && !(step.is_finite() && step > 0.0 && step <= MAX_TEXT_INCHES)
        {
            return Err(Problem::bad(format!("`default_tab` must be more than 0 and at most {MAX_TEXT_INCHES} inches")));
        }
        check_shares(self.line, self.bullet_size)?;
        if let Some(chars) = self.bullet_chars.as_deref() {
            if chars.chars().count() > MAX_BULLET_CHARS {
                return Err(Problem::bad(format!("`bullet_chars` must be at most {MAX_BULLET_CHARS} characters")));
            }
            diacraft_doc::check_text(chars).map_err(|problem| Problem::bad(format!("`bullet_chars` {problem}")))?;
        }
        if let Some(language) = self.language.as_deref() {
            diacraft_doc::lang::parse(language)
                .map_err(|problem| Problem::bad(format!("`language` must be a language tag such as en-US: {problem}")))?;
        }
        if self.tabs.is_some() && self.tabs_add.is_some() {
            return Err(Problem::bad("give `tabs` (the stops the text is to have) or `tabs_add` (stops to add), not both"));
        }
        if self.tabs_slots.is_some() && (self.tabs.is_some() || self.tabs_add.is_some()) {
            return Err(Problem::bad(
                "give `tabs_slots` (the dialog's change of its list) or `tabs` (the stops the text is to have) or `tabs_add` (stops to add), not both",
            ));
        }
        for (name, stops) in [("tabs", &self.tabs), ("tabs_add", &self.tabs_add)] {
            if let Some(stops) = stops {
                sorted_stops(name, stops)?;
            }
        }
        if let Some(slots) = &self.tabs_slots {
            sorted_stops("tabs_slots.from", &slots.from)?;
            sorted_stops("tabs_slots.to", &slots.to)?;
        }
        self.face().map(|_| ())
    }
}

/// Sets what `format` names in the text of the shapes `ids` of a page (the shapes inside a group, for a group, and a group's own words when it shows
/// any). `range` is `start`
/// and `end`, in characters of the one shape named. → how many shapes were written to; the document is not touched when that is none.
pub fn format_text(doc: &mut Document, page: u32, ids: &[u32], range: Option<(usize, usize)>, format: &TextFormat) -> Result<usize, Problem> {
    format.check()?;
    if format.is_empty() {
        return Ok(0);
    }
    let shapes = match range {
        Some(_) => vec![single(doc, page, ids)?],
        None => text_targets(doc, page, ids)?,
    };
    // The tab stops each shape is given, and the shapes that are given them and are not formatted otherwise: a group, and the groups inside it.
    let tabs = tab_jobs(doc, page, ids, range, &shapes, format)?;
    // The face the cells will name, and whether the table lacks it.
    let face = format.face()?.map(|wanted| face_in_table(doc, &wanted));
    if let Some((_, true)) = &face
        && doc.fonts.len() >= MAX_FACE_NAMES
    {
        return Err(Problem::failed(format!("the font table holds {MAX_FACE_NAMES} faces already")));
    }
    // A theme colour or default is answered by the page's theme: the shapes follow it, and read it (`shape_cells.rs`).
    let themed = format.color.is_some_and(TextPaint::is_themed) && selection_of(doc, page).is_some_and(|s| s.is_themed());
    if themed {
        // One pass over the places already resolved, charged and capped (`follow_page_theme_refs`).
        follow_page_theme_refs(doc, page, &shapes)?;
    }
    let picked = match format.color {
        Some(TextPaint::Theme(pick)) => Some(pick_colour(doc, page, pick).unwrap_or(Rgb(0, 0, 0)).hex()),
        _ => None,
    };
    let mut edits = Edits::default();
    let mut texts: Vec<(ShapeRef, Vec<TextPart>)> = Vec::new();
    let mut formatted = 0_usize;
    {
        let mut ctx = eval_ctx();
        let reader = Reader::new(doc, &mut ctx);
        let work = Work { doc, reader: &reader, f: format, face: face.as_ref().map(|(name, _)| &**name), picked: picked.as_deref() };
        let jobs = tabs.as_ref().map(|plan| plan.jobs(&reader, doc, format)).transpose()?;
        let job_of = |at: &ShapeRef| jobs.as_ref().and_then(|jobs| jobs.get(&at.path));
        for at in &shapes {
            let real = work.plan_shape(at, range, &mut edits, &mut texts, true, job_of(at))?;
            formatted = formatted.saturating_add(usize::from(real));
            if real && themed {
                let mut scheme = Edits::default();
                plan_scheme(doc, &reader, &SheetRef::Shape(at.clone()), &mut scheme);
                edits.append(scheme);
            }
        }
        // The shapes that take a list of tab stops and nothing else: the groups with no words of their own, and the groups inside them.
        for at in tabs.iter().flat_map(|plan| plan.extra.iter()) {
            let real = work.plan_shape(at, None, &mut edits, &mut texts, false, job_of(at))?;
            formatted = formatted.saturating_add(usize::from(real));
        }
    }
    if formatted == 0 {
        return Ok(0);
    }
    for (at, parts) in texts {
        let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
        // The text's ODF data goes with it (`Text.ext`: the file's paragraphs as it held them, which the writer matches to these by content).
        let ext = shape.text.as_ref().map(|t| t.ext.clone()).unwrap_or_default();
        shape.text = Some(Arc::new(Text { parts, ext }));
    }
    if let Some((name, true)) = face {
        Arc::make_mut(&mut doc.fonts).push(FaceName { name_u: name, raw: Default::default(), ext: Default::default() });
    }
    edits.apply(doc, page)?;
    Ok(formatted)
}

/// What a shape is to do with tab stops.
#[derive(Clone, Debug)]
enum TabJob {
    /// Hold exactly this list.
    Whole(Arc<[TabStop]>),
    /// Gain these stops beside its own rows'.
    Add(Arc<[TabStop]>),
    /// Take the changed slots of the dialog's list and keep its own stops in the others.
    Slots(Arc<TabSlots>),
}

/// The shapes a command with `tabs` or `tabs_add` gives stops to, besides the shapes it formats otherwise.
struct TabPlan {
    /// Every shape that takes stops, with the `ID` named that it was reached for and whether it is that shape itself, in the order of the walk (a group before its members).
    nodes: Vec<(ShapeRef, u32, bool)>,
    /// The shapes among them that [`text_targets`] does not name: a group with no words of its own, and the groups inside it.
    extra: Vec<ShapeRef>,
}

/// The tab stops of the command, for each shape that takes them: none when the command names no stops. With a range, the one shape takes them as they are given.
/// Without, **a group named and every shape inside it, at every depth, groups and shapes with no words among them, take a whole list** (`tabs` as given, and `tabs_add` as the
/// group's own list and the stops given, see [`TabPlan::jobs`]), and a shape named that is no group takes `tabs` or `tabs_add` as it always did.
fn tab_jobs(
    doc: &Document,
    page: u32,
    ids: &[u32],
    range: Option<(usize, usize)>,
    shapes: &[ShapeRef],
    format: &TextFormat,
) -> Result<Option<TabPlan>, Problem> {
    if format.tabs.is_none() && format.tabs_add.is_none() && format.tabs_slots.is_none() {
        return Ok(None);
    }
    if range.is_some() {
        let nodes = shapes.iter().map(|at| (at.clone(), ids.first().copied().unwrap_or(0), false)).collect();
        return Ok(Some(TabPlan { nodes, extra: Vec::new() }));
    }
    let in_text: HashSet<&[u32]> = shapes.iter().map(|at| at.path.as_slice()).collect();
    let reached = tab_targets(doc, page, ids)?;
    let extra = reached.iter().filter(|target| !in_text.contains(target.at.path.as_slice())).map(|target| target.at.clone()).collect();
    let nodes = reached.into_iter().map(|target| (target.at, target.named, target.top)).collect();
    Ok(Some(TabPlan { nodes, extra }))
}

impl TabPlan {
    /// What each shape is to do, by its path. `tabs` goes to every shape as given. `tabs_add` goes to a shape named that holds no members as it always did, and to a **group named**
    /// as a whole list, **the group's own stops with the ones given at the places given taking the place of its own** (ours: census question Q6 (c)), which goes to the group
    /// and to every shape inside it. A list that would pass 60 stops refuses the command in words that name the group.
    fn jobs(&self, reader: &Reader<'_, '_>, doc: &Document, format: &TextFormat) -> Result<HashMap<Vec<u32>, TabJob>, Problem> {
        let mut jobs: HashMap<Vec<u32>, TabJob> = HashMap::with_capacity(self.nodes.len());
        if let Some(stops) = &format.tabs {
            let whole: Arc<[TabStop]> = sorted_stops("tabs", stops)?.into();
            for (at, _, _) in &self.nodes {
                jobs.insert(at.path.clone(), TabJob::Whole(Arc::clone(&whole)));
            }
            return Ok(jobs);
        }
        if let Some(slots) = &format.tabs_slots {
            let law = TabSlots { from: sorted_stops("tabs_slots.from", &slots.from)?, to: sorted_stops("tabs_slots.to", &slots.to)? };
            // The list as it opened is the list at OK: no slot changed, and no shape is written (nor a text with several rows folded to one).
            if law.is_unchanged() {
                return Ok(jobs);
            }
            let law = Arc::new(law);
            for (at, _, _) in &self.nodes {
                jobs.insert(at.path.clone(), TabJob::Slots(Arc::clone(&law)));
            }
            return Ok(jobs);
        }
        let Some(stops) = &format.tabs_add else { return Ok(jobs) };
        let added: Arc<[TabStop]> = sorted_stops("tabs_add", stops)?.into();
        if added.is_empty() {
            return Ok(jobs);
        }
        // The whole list of each group named.
        let mut lists: HashMap<u32, Arc<[TabStop]>> = HashMap::new();
        for (at, named, top) in &self.nodes {
            if !*top || doc.shape(at).is_none_or(|shape| shape.children.is_empty()) {
                continue;
            }
            let (now, more) = own_tabs(reader, doc, at, None);
            let mut wanted: Vec<TabStop> =
                now.iter().copied().filter(|held| !added.iter().any(|new| same_place(new.position, held.position))).collect();
            wanted.extend_from_slice(&added);
            if more || wanted.len() > MAX_TAB_STOPS {
                let id = doc.shape(at).map_or(0, |shape| shape.id);
                return Err(Problem::failed(format!("shape {id} would hold more than {MAX_TAB_STOPS} tab stops, so nothing was changed")));
            }
            wanted.shared_sort_by(|a, b| a.position.total_cmp(&b.position));
            lists.insert(*named, wanted.into());
        }
        for (at, named, _) in &self.nodes {
            let job = match lists.get(named) {
                Some(list) => TabJob::Whole(Arc::clone(list)),
                None => TabJob::Add(Arc::clone(&added)),
            };
            jobs.insert(at.path.clone(), job);
        }
        Ok(jobs)
    }
}

/// A range must be of the characters there are: `start` not above `end`, and `end` not past the `total` (fields are not counted). Every command that
/// takes a range (`text.format`, and `shape.formatting` with `start` and `end`) refuses a bad one in these words, with the document untouched.
pub(super) fn check_range(start: usize, end: usize, total: usize) -> Result<(), Problem> {
    if start > end || end > total {
        return Err(Problem::bad(format!(
            "the range {start} to {end} is not within the text, which has {total} characters (fields are not counted); `start` must not be more than `end`"
        )));
    }
    Ok(())
}

/// The one shape a range is about: a shape, or a group that shows words of its own (an org chart position's). A group that shows none holds no
/// characters of its own and is refused in words.
pub(super) fn single(doc: &Document, page: u32, ids: &[u32]) -> Result<ShapeRef, Problem> {
    let [id] = ids else { return Err(Problem::bad("a range of characters is of one shape: name one shape")) };
    let at = require_shape(doc, page, *id)?;
    if doc.shape(&at).is_some_and(|s| !s.children.is_empty()) && !holds_words(doc, &at) {
        return Err(Problem::bad("a group holds no characters of its own: name a shape inside it"));
    }
    Ok(at)
}

/// The name the font table gives a face, and whether it is to be added.
fn face_in_table(doc: &Document, wanted: &str) -> (Arc<str>, bool) {
    if let Some(found) = doc.fonts.iter().find(|f| &*f.name_u == wanted).or_else(|| doc.fonts.iter().find(|f| f.name_u.eq_ignore_ascii_case(wanted)))
    {
        return (Arc::clone(&found.name_u), false);
    }
    (Arc::from(wanted), true)
}

/// How many characters a text holds.
pub(super) fn total_chars(parts: &[TextPart]) -> usize {
    parts.iter().map(|p| if let TextPart::Chars(s) = p { s.chars().count() } else { 0 }).fold(0, usize::saturating_add)
}

/// The rows of a section a shape resolves to, found once for a command and held by `IX`; and the rows the root style adds for a shape with no
/// style link, which the renderer reads in their place.
struct Rows<'d> {
    own: HashMap<u32, EffectiveRow<'d>>,
    root: HashMap<u32, EffectiveRow<'d>>,
}

impl<'d> Rows<'d> {
    fn new(res: &Resolver<'d>, sheet: &SheetRef, kind: Kind) -> Rows<'d> {
        let key = SectionKey::new(kind.section(), None);
        let by_ix = |at: &SheetRef| -> HashMap<u32, EffectiveRow<'d>> {
            let rows = res.effective_rows(at, &key).unwrap_or_default();
            rows.into_iter().filter_map(|row| if let RowKey::Ix(ix) = row.key { Some((ix, row)) } else { None }).collect()
        };
        let root = if matches!(sheet, SheetRef::Shape(_)) { by_ix(&SheetRef::Style(0)) } else { HashMap::new() };
        Rows { own: by_ix(sheet), root }
    }

    /// The first `IX` above every row of the section the shape resolves, and every row the text names.
    fn next_free(&self, parts: &[TextPart], kind: Kind) -> u32 {
        let named = rows_named(parts, kind).into_iter().max().unwrap_or(0);
        let held = self.own.keys().chain(self.root.keys()).copied().max().unwrap_or(0);
        named.max(held).saturating_add(1)
    }

    /// The cells the row `ix` resolves to, as local cells: the formulas as written and the values saved.
    fn copy(&self, ix: u32) -> BTreeMap<CellName, Cell> {
        let mut out: BTreeMap<CellName, Cell> = BTreeMap::new();
        for row in [self.own.get(&ix), self.root.get(&ix)].into_iter().flatten() {
            for (name, found) in &row.cells {
                if out.contains_key(name) {
                    continue;
                }
                let formula = found.formula.cell.map_or(FormulaSlot::Absent, |c| match &c.formula {
                    FormulaSlot::Local(f) => FormulaSlot::Local(Arc::clone(f)),
                    FormulaSlot::NoFormula => FormulaSlot::NoFormula,
                    FormulaSlot::Absent | FormulaSlot::Inherit => FormulaSlot::Absent,
                });
                let value = found.value.cell.and_then(|c| c.value.clone());
                if value.is_none() && formula == FormulaSlot::Absent {
                    continue;
                }
                let unit = found.formula.cell.and_then(|c| c.unit.clone()).or_else(|| found.value.cell.and_then(|c| c.unit.clone()));
                out.insert(name.clone(), Cell { formula, value, unit, ..Cell::default() });
            }
        }
        out
    }
}

/// What a command works with: the document, the reader of its cells, the format and the face it names.
struct Work<'w, 'd, 'c> {
    doc: &'d Document,
    reader: &'w Reader<'d, 'c>,
    f: &'w TextFormat,
    face: Option<&'w str>,
    /// What a theme colour of the format comes to on the page, as the text its cell holds until the recalculation works it out on the shape.
    picked: Option<&'w str>,
}

impl Work<'_, '_, '_> {
    /// Plans the writes for one shape into `edits` and `texts`. With `text` false the shape takes its `tab` job alone (a group with no words of its own): nothing else
    /// of the format is written to it. → whether anything is to change.
    fn plan_shape(
        &self,
        at: &ShapeRef,
        range: Option<(usize, usize)>,
        edits: &mut Edits,
        texts: &mut Vec<(ShapeRef, Vec<TextPart>)>,
        text: bool,
        tab: Option<&TabJob>,
    ) -> Result<bool, Problem> {
        let sheet = SheetRef::Shape(at.clone());
        // A range counts the characters the shape shows: its own text, or its master's when it holds none; a range that splits runs then writes the shape's own text, made of those parts.
        let shown = shown_parts(self.doc, at);
        let mut local = Edits::default();
        let mut parts: Option<Vec<TextPart>> = None;
        let mut real = if text { self.plan_text(at, &sheet, range, &shown, &mut parts, &mut local)? } else { false };
        match tab {
            Some(TabJob::Whole(stops)) => real |= self.plan_tabs(&sheet, stops, &shown, &mut parts, &mut local)?,
            Some(TabJob::Add(stops)) => real |= self.plan_tabs_add(at, &sheet, stops, &mut local)?,
            Some(TabJob::Slots(slots)) => real |= self.plan_tabs_slots(at, &sheet, slots, &shown, &mut parts, &mut local)?,
            None => {}
        }
        if !real {
            return Ok(false);
        }
        edits.append(local);
        if let Some(parts) = parts {
            texts.push((at.clone(), parts));
        }
        Ok(true)
    }

    /// Plans what the format writes to the text of the shape at `at`, but its tab stops, which [`Work::plan_shape`] plans. `shown` is the text the shape shows, and `parts` is made when
    /// a range splits runs. → whether anything is to change.
    fn plan_text(
        &self,
        at: &ShapeRef,
        sheet: &SheetRef,
        range: Option<(usize, usize)>,
        shown: &[TextPart],
        parts: &mut Option<Vec<TextPart>>,
        local: &mut Edits,
    ) -> Result<bool, Problem> {
        let own: &[TextPart] = shown;
        let total = total_chars(own);
        // A range is of the characters there are. A text with none has nothing to split: it is formatted whole.
        if let Some((start, end)) = range {
            check_range(start, end, total)?;
        }
        let range = match range {
            Some(_) if total == 0 => None,
            other => other,
        };
        let mut real = false;
        if self.f.character() {
            match range {
                Some((from, to)) if from < to => {
                    let (changed, split_parts) = self.split_kind(sheet, Kind::Run, parts.as_deref().unwrap_or(own), from, to, local)?;
                    real |= changed;
                    *parts = split_parts.or(parts.take());
                }
                Some(_) => {}
                None => real |= self.whole(at, sheet, Kind::Run, local)?,
            }
        }
        if self.f.paragraph() {
            match range {
                Some((from, to)) => {
                    let current = parts.as_deref().unwrap_or(own);
                    if let Some((start, end)) = paragraph_bounds(current, from, to) {
                        let (changed, split_parts) = self.split_kind(sheet, Kind::Paragraph, current, start, end, local)?;
                        real |= changed;
                        *parts = split_parts.or(parts.take());
                    }
                }
                None => real |= self.whole(at, sheet, Kind::Paragraph, local)?,
            }
        }
        if let Some(v) = self.f.valign {
            real |= local.put(self.doc, sheet, CellAddr::direct("VerticalAlign"), &New::whole(v.cell()));
        }
        if let Some(down) = self.f.vertical {
            real |= local.put(self.doc, sheet, CellAddr::direct("TextDirection"), &New::whole(u32::from(down)));
        }
        if let Some(step) = self.f.default_tab {
            real |= self.put_number(sheet, CellAddr::direct("DefaultTabStop"), 0.5, step, local);
        }
        for (name, points) in MARGIN_CELLS.into_iter().zip(self.f.margins) {
            if let Some(points) = points {
                real |= self.put_number(sheet, CellAddr::direct(name), 0.0, points / 72.0, local);
            }
        }
        Ok(real)
    }

    /// The whole text: the rows its markers name, or row 0, changed where they are. → whether any cell is to change.
    fn whole(&self, at: &ShapeRef, sheet: &SheetRef, kind: Kind, local: &mut Edits) -> Result<bool, Problem> {
        let text = text_of(&self.reader.res, at);
        let mut rows = text.as_deref().map(|t| rows_named(&t.parts, kind)).unwrap_or_default();
        if rows.is_empty() {
            rows.push(0);
        }
        self.in_place(sheet, kind, &rows, local)
    }

    /// Changes the rows named where they are. → whether any cell is to change. A text that names more rows than a section numbers is refused
    /// before any is planned: a row is several cells, and a text may name millions of markers.
    fn in_place(&self, sheet: &SheetRef, kind: Kind, rows: &[u32], local: &mut Edits) -> Result<bool, Problem> {
        if rows.len() > MAX_NAMED_ROWS {
            return Err(too_many_rows());
        }
        let mut real = false;
        for row in rows {
            for (name, new) in self.row_changes(sheet, kind, *row) {
                real |= local.put(self.doc, sheet, row_addr(kind.section(), *row, name), &new);
            }
        }
        Ok(real)
    }

    /// Splits the runs (or paragraphs) of `current` at the ends of `from..to` and writes the rows. → whether any cell is to change,
    /// and the parts of the text after the split when there is one.
    fn split_kind(
        &self,
        sheet: &SheetRef,
        kind: Kind,
        current: &[TextPart],
        from: usize,
        to: usize,
        local: &mut Edits,
    ) -> Result<(bool, Option<Vec<TextPart>>), Problem> {
        let rows = Rows::new(&self.reader.res, sheet, kind);
        let mut alloc = Alloc::starting_at(rows.next_free(current, kind));
        let plan = split(current, kind, from, to, &mut alloc)?;
        let Some(mut parts) = plan.parts else {
            // The range is whole runs: their rows change where they are.
            return Ok((self.in_place(sheet, kind, &plan.modify, local)?, None));
        };
        let section = kind.section();
        // What the split writes is kept apart until it is known that the format changes something: a bold on text that is bold cuts nothing.
        let mut mine = Edits::default();
        // The rows the text names now, each once, in the order they first appear (a new run's is the next free `IX`). A split writes a row for each, so
        // a text that names more than a section numbers is refused here, before a row is planned; it cannot get this far with a row above 65,535 (a
        // new marker needs a number above the highest and there is none), and the check says so in one place.
        let named = rows_named(&parts, kind);
        if named.len() > MAX_NAMED_ROWS {
            return Err(too_many_rows());
        }
        let renumber = named.first() == Some(&0) && !self.inherits_rows_above_zero(&rows, sheet, kind);
        if renumber {
            number_rows_in_text_order(&mut parts, kind, &named);
        }
        let copies: HashMap<u32, u32> = plan.copies.iter().copied().collect();
        let in_range: HashSet<u32> = plan.modify.iter().copied().collect();
        let names = touched(kind, self.f);
        let mut real = false;
        for (position, row) in named.iter().enumerate() {
            let new = if renumber { u32::try_from(position).unwrap_or(u32::MAX) } else { *row };
            let is_new = copies.contains_key(row);
            let source = copies.get(row).copied().unwrap_or(*row);
            let changing = in_range.contains(row);
            if !is_new && new == *row && holds_row(self.doc, sheet, section, *row) {
                // A row that stays and holds cells already: left as it is, or changed where it is.
                if changing {
                    real |= self.in_place(sheet, kind, &[*row], &mut mine)?;
                }
                continue;
            }
            let mut cells = rows.copy(source);
            fill_touched(self.reader, sheet, kind, source, &names, &mut cells);
            if changing {
                real |= self.change_cells(sheet, kind, source, &mut cells)?;
            }
            // A row past the first is whole: what the copy does not hold (a root that states nothing, a row an `.odg` gave) is the value the renderer assumes, and a reader of
            // the file takes nothing for such a row from the styles, nor from a master's row of another run's `IX`. Row 0 leans on the styles.
            if new >= 1 {
                diacraft_doc::root_text::complete_row_cells(section, &mut cells);
            }
            mine.set_row(sheet, section, new, cells);
        }
        if !real {
            return Ok((false, None));
        }
        if renumber {
            // The rows the old markers named past the last number are not named now: all of them go in one pass over the section (`Edits::apply`).
            for old in rows_named(current, kind) {
                if usize::try_from(old).is_ok_and(|old| old >= named.len()) && holds_row(self.doc, sheet, section, old) {
                    mine.remove_row(sheet, section, old);
                }
            }
        }
        local.append(mine);
        Ok((true, Some(parts)))
    }

    /// Whether a master or a style holds a row of the section at `IX` 1 or above for this shape, which a row of the shape's own at that `IX` would be
    /// merged with. **From the rows the command has already found** (`Rows`, once for the command), with no copy of the document: a row of the shape's
    /// effective rows with a cell that `Resolver::inherits` says a master or a style would give if the shape held none of its own, and any row of the
    /// root style at `IX` 1 or above, which `Rows` adds for every shape and which the renderer reads in place of a cell the shape and its chain lack
    /// (so the answer agrees with the rows that are copied). The cost is the cells of the shape's own rows, once.
    fn inherits_rows_above_zero(&self, rows: &Rows<'_>, sheet: &SheetRef, kind: Kind) -> bool {
        if rows.root.iter().any(|(ix, row)| *ix >= 1 && !row.cells.is_empty()) {
            return true;
        }
        rows.own.iter().any(|(ix, row)| {
            *ix >= 1 && row.cells.iter().any(|(name, _)| self.reader.res.inherits(sheet, &row_addr(kind.section(), *ix, name.as_str())))
        })
    }

    /// Changes the cells of a row held in `cells` (a copy of the row `source`), as the format says. → whether any cell is to change.
    fn change_cells(&self, sheet: &SheetRef, kind: Kind, source: u32, cells: &mut BTreeMap<CellName, Cell>) -> Result<bool, Problem> {
        let mut real = false;
        for (name, new) in self.row_changes(sheet, kind, source) {
            let old = cells.get(name);
            if old.is_some_and(Cell::is_guarded) {
                return Err(Problem::failed(format!("the cell {name} is protected by GUARD and cannot be formatted")));
            }
            let cell = new.written_over(old);
            if old != Some(&cell) {
                real = true;
                cells.insert(CellName::new(name), cell);
            }
        }
        Ok(real)
    }

    /// The cells of a row to write for the format, with the row `base` standing for what the row is now (the row itself, or the row a new one is a
    /// copy of).
    fn row_changes(&self, sheet: &SheetRef, kind: Kind, base: u32) -> Vec<(&'static str, New)> {
        let (reader, f) = (self.reader, self.f);
        let mut out: Vec<(&'static str, New)> = Vec::new();
        match kind {
            Kind::Run => {
                if let Some(face) = self.face {
                    out.push(("Font", New::Value(face.to_owned())));
                }
                if let Some(points) = f.size {
                    out.push(("Size", New::number(points / 72.0)));
                }
                if f.bold.is_some() || f.italic.is_some() || f.underline.is_some() || f.case.is_some() {
                    let addr = row_addr("Character", base, "Style");
                    let was = reader.num(sheet, &addr, 0.0).clamp(0.0, 255.0).round() as u32;
                    let mut bits = was;
                    for (flag, bit) in [(f.bold, 1_u32), (f.italic, 2), (f.underline, 4)] {
                        match flag {
                            Some(true) => bits |= bit,
                            Some(false) => bits &= !bit,
                            None => {}
                        }
                    }
                    // Small capitals are a bit of `Style`, and one case is chosen at a time.
                    match f.case {
                        Some(Case::SmallCaps) => bits |= SMALL_CAPS_BIT,
                        Some(_) => bits &= !SMALL_CAPS_BIT,
                        None => {}
                    }
                    if bits != was || !plain(reader, sheet, &addr) {
                        out.push(("Style", New::whole(bits)));
                    }
                }
                if let Some(case) = f.case {
                    let addr = row_addr("Character", base, "Case");
                    let now = reader.num(sheet, &addr, 0.0);
                    if now != f64::from(case.cell()) || !plain(reader, sheet, &addr) {
                        out.push(("Case", New::whole(case.cell())));
                    }
                }
                if let Some(on) = f.strike {
                    let addr = row_addr("Character", base, "Strikethru");
                    let was = reader.num(sheet, &addr, 0.0) != 0.0;
                    if was != on || !plain(reader, sheet, &addr) {
                        out.push(("Strikethru", New::whole(u32::from(on))));
                    }
                }
                if let Some(color) = f.color {
                    out.push((
                        "Color",
                        match color {
                            TextPaint::Colour(rgb) => New::Colour(rgb),
                            TextPaint::Theme(pick) => New::Theme { formula: pick.formula(), value: self.picked.unwrap_or("#000000").to_owned() },
                            TextPaint::Default => New::Themed,
                        },
                    ));
                }
                self.dialog_run_changes(sheet, base, &mut out);
            }
            Kind::Paragraph => {
                if let Some(align) = f.align {
                    let addr = row_addr("Paragraph", base, "HorzAlign");
                    let now = reader.num(sheet, &addr, 1.0);
                    if Align::from_cell(now) != align || now.fract() != 0.0 || !plain(reader, sheet, &addr) {
                        out.push(("HorzAlign", New::whole(align.cell())));
                    }
                }
                if let Some(bullet) = f.bullet {
                    self.bullet_changes(sheet, base, bullet, &mut out);
                }
                if let Some(step) = f.indent {
                    // The step is taken from the indent the row has after a bullet put on it in the same call: a bullet and a step make 0.5.
                    let hung = out.iter().rev().find_map(|(name, new)| match new {
                        New::Value(text) if *name == "IndLeft" => text.parse::<f64>().ok(),
                        _ => None,
                    });
                    let now = hung.unwrap_or_else(|| reader.num(sheet, &row_addr("Paragraph", base, "IndLeft"), 0.0));
                    if let Some(to) = indent_to(now, step) {
                        out.retain(|(name, _)| *name != "IndLeft");
                        out.push(("IndLeft", New::number(to)));
                    }
                }
                if let Some(direction) = f.direction {
                    let addr = row_addr("Paragraph", base, "Flags");
                    let now = reader.num(sheet, &addr, 0.0);
                    if Direction::from_cell(now) != direction || now.fract() != 0.0 || now.abs() > 1.0 || !plain(reader, sheet, &addr) {
                        out.push(("Flags", New::whole(direction.cell())));
                    }
                }
                self.dialog_paragraph_changes(sheet, base, &mut out);
            }
        }
        out
    }
}

impl Work<'_, '_, '_> {
    /// The cells a bullet writes in the paragraph row `base`: `Bullet`, and the hanging form of the indents when the bullet is put on a paragraph that has
    /// none and taken off one that has exactly it.
    fn bullet_changes(&self, sheet: &SheetRef, base: u32, bullet: u8, out: &mut Vec<(&'static str, New)>) {
        let reader = self.reader;
        let at = |name: &str| row_addr("Paragraph", base, name);
        let now = reader.num(sheet, &at("Bullet"), 0.0);
        if now != f64::from(bullet) || !plain(reader, sheet, &at("Bullet")) {
            out.push(("Bullet", New::whole(u32::from(bullet))));
        }
        let (left, first) = (reader.num(sheet, &at("IndLeft"), 0.0), reader.num(sheet, &at("IndFirst"), 0.0));
        let was_bulleted = now != 0.0;
        if bullet != 0 && !was_bulleted && left == 0.0 && first == 0.0 {
            out.push(("IndLeft", New::number(HANG)));
            out.push(("IndFirst", New::number(-HANG)));
        } else if bullet == 0 && was_bulleted && left == HANG && first == -HANG {
            out.push(("IndLeft", New::whole(0)));
            out.push(("IndFirst", New::whole(0)));
        }
    }
}

impl Work<'_, '_, '_> {
    /// The Character cells of the Text dialog's boxes: `Pos`, `ColorTrans`, `FontScale`, `Letterspace` and `LangID`.
    fn dialog_run_changes(&self, sheet: &SheetRef, base: u32, out: &mut Vec<(&'static str, New)>) {
        let f = self.f;
        for (name, default, want) in [
            ("Pos", 0.0, f.position.map(|p| f64::from(p.cell()))),
            ("ColorTrans", 0.0, f.transparency.map(|percent| percent / 100.0)),
            ("FontScale", 1.0, f.scale.map(|percent| percent / 100.0)),
            ("Letterspace", 0.0, f.spacing.map(|points| points / 72.0)),
        ] {
            if let Some(want) = want {
                self.number_change(sheet, row_addr("Character", base, name), name, default, want, out);
            }
        }
        if let Some(tag) = f.language.as_deref() {
            self.text_change(sheet, row_addr("Character", base, "LangID"), "LangID", tag, out);
        }
    }

    /// The Paragraph cells of the Text dialog's boxes: the indents, the spacing and the bullet's characters, size and text position. An indent
    /// given is the one written, over the hanging form a bullet put on in the same call brings.
    fn dialog_paragraph_changes(&self, sheet: &SheetRef, base: u32, out: &mut Vec<(&'static str, New)>) {
        let f = self.f;
        for (name, given) in [("IndLeft", f.ind_left), ("IndFirst", f.ind_first)] {
            if let Some(inches) = given {
                out.retain(|(written, _)| *written != name);
                self.number_change(sheet, row_addr("Paragraph", base, name), name, 0.0, inches, out);
            }
        }
        for (name, default, want) in [
            ("IndRight", 0.0, f.ind_right),
            ("SpBefore", 0.0, f.space_before.map(|points| points / 72.0)),
            ("SpAfter", 0.0, f.space_after.map(|points| points / 72.0)),
            ("SpLine", -1.2, f.line.map(LineSpacing::cell)),
            ("BulletFontSize", -1.0, f.bullet_size.map(BulletSize::cell)),
            ("TextPosAfterBullet", 0.0, f.text_position),
        ] {
            if let Some(want) = want {
                self.number_change(sheet, row_addr("Paragraph", base, name), name, default, want, out);
            }
        }
        if let Some(chars) = f.bullet_chars.as_deref() {
            self.text_change(sheet, row_addr("Paragraph", base, "BulletStr"), "BulletStr", chars, out);
        }
    }

    /// Plans `want` for a number cell when it holds another number, a formula or the theme's marker.
    fn number_change(&self, sheet: &SheetRef, addr: CellAddr, name: &'static str, default: f64, want: f64, out: &mut Vec<(&'static str, New)>) {
        let now = self.reader.num(sheet, &addr, default);
        if (now - want).abs() > 1.0e-12 || !plain(self.reader, sheet, &addr) {
            out.push((name, New::number(want)));
        }
    }

    /// Plans `want` for a text cell when it holds another text, a formula or nothing (`""` stands for an empty or missing cell).
    fn text_change(&self, sheet: &SheetRef, addr: CellAddr, name: &'static str, want: &str, out: &mut Vec<(&'static str, New)>) {
        let same = match self.reader.val(sheet, &addr) {
            Val::Text(now) => &*now == want,
            Val::Missing => want.is_empty(),
            Val::Num(_) | Val::Colour(_) => false,
        };
        if !same || !plain(self.reader, sheet, &addr) {
            out.push((name, New::Value(want.to_owned())));
        }
    }

    /// Plans a number for a cell directly under the shape when it holds another. → whether a write is planned.
    fn put_number(&self, sheet: &SheetRef, addr: CellAddr, default: f64, want: f64, local: &mut Edits) -> bool {
        let now = self.reader.num(sheet, &addr, default);
        if (now - want).abs() <= 1.0e-12 && plain(self.reader, sheet, &addr) {
            return false;
        }
        local.put(self.doc, sheet, addr, &New::number(want))
    }

    /// (census answer; ours that there is no range of stops, which R6 says is the selected
    /// paragraphs or the whole block): the stops are set for the whole text, with or without a range, **in one `Tabs` row, the first the text names (row 0 when it names none),
    /// which every paragraph then names**. A text that names several rows is given the list in the first, every marker of the text is made to name it, and each other row that
    /// holds stops goes: a row of the shape's own is taken out, a row a master or a style gives is deleted here (`Del`). A text that names one row is written in place, its markers as
    /// they are. A row whose stops are already the ones asked is left as it is; any other is written whole, the stops in order of their place from `Position0`. **With no stop
    /// every row goes out** and the markers stay. `shown` is the text the shape shows and `parts` the text a range made of it, if it did; the markers are changed in the last of
    /// them (a text a master gives is then the shape's own, as a range makes it). → whether any row or marker is to change.
    fn plan_tabs(
        &self,
        sheet: &SheetRef,
        stops: &[TabStop],
        shown: &[TextPart],
        parts: &mut Option<Vec<TextPart>>,
        local: &mut Edits,
    ) -> Result<bool, Problem> {
        self.plan_tabs_sorted(sheet, &sorted_stops("tabs", stops)?, shown, parts, local)
    }

    /// [`Work::plan_tabs`] for the stops `wanted` already checked and in order of their place.
    fn plan_tabs_sorted(
        &self,
        sheet: &SheetRef,
        wanted: &[TabStop],
        shown: &[TextPart],
        parts: &mut Option<Vec<TextPart>>,
        local: &mut Edits,
    ) -> Result<bool, Problem> {
        let current: &[TextPart] = parts.as_deref().unwrap_or(shown);
        let rows = tab_rows(current);
        if rows.len() > MAX_NAMED_ROWS {
            return Err(too_many_rows());
        }
        let mut real = false;
        for (n, ix) in rows.iter().enumerate() {
            let now = read_stops(self.reader, sheet, *ix);
            // The first row takes the list; with no list every row goes out, and with one every other row that holds stops does.
            let want: &[TabStop] = if n == 0 { wanted } else { &[] };
            real |= self.plan_tab_row(sheet, *ix, &now, want, local);
        }
        if rows.len() > 1 && !wanted.is_empty() {
            let Some(first) = rows.first().copied() else { return Ok(real) };
            let mut folded: Vec<TextPart> = current.to_vec();
            for part in &mut folded {
                if let TextPart::Tp(ix) = part {
                    *ix = first;
                }
            }
            *parts = Some(folded);
            real = true;
        }
        Ok(real)
    }

    /// Census answers (c): the shape's own stops, those of the first `Tabs` row its text names, take the slot
    /// change of the dialog's list ([`apply_slots`]), and the result is written as the whole list of the text, one row (the other rows go out, every marker names the first). A row that
    /// names more stops than are read refuses the command in words that name the shape, so that nothing is changed (a file's row would lose the others). → whether any row or marker is to change.
    fn plan_tabs_slots(
        &self,
        at: &ShapeRef,
        sheet: &SheetRef,
        slots: &TabSlots,
        shown: &[TextPart],
        parts: &mut Option<Vec<TextPart>>,
        local: &mut Edits,
    ) -> Result<bool, Problem> {
        let current: &[TextPart] = parts.as_deref().unwrap_or(shown);
        let rows = tab_rows(current);
        if rows.len() > MAX_NAMED_ROWS {
            return Err(too_many_rows());
        }
        let (own, more) = rows.first().map_or((Vec::new(), false), |first| read_row_stops(self.reader, sheet, *first));
        let wanted = apply_slots(&own, slots);
        if more || wanted.len() > MAX_TAB_STOPS {
            let id = self.doc.shape(at).map_or(0, |shape| shape.id);
            return Err(Problem::failed(format!("shape {id} would hold more than {MAX_TAB_STOPS} tab stops, so nothing was changed")));
        }
        self.plan_tabs_sorted(sheet, &wanted, shown, parts, local)
    }

    /// Census answer: each `Tabs` row the shape's text names keeps its stops and
    /// gains `stops`, one at a place the row holds taking that stop's place (ours: no place holds two stops). A row that would then hold more than 60 stops refuses
    /// the whole command, in words that name the shape (ours: nothing of it), so that nothing is changed. → whether any row is to change.
    fn plan_tabs_add(&self, at: &ShapeRef, sheet: &SheetRef, stops: &[TabStop], local: &mut Edits) -> Result<bool, Problem> {
        let added = sorted_stops("tabs_add", stops)?;
        if added.is_empty() {
            return Ok(false);
        }
        let mut real = false;
        for ix in self.tab_rows_of(at)? {
            let (now, more) = read_row_stops(self.reader, sheet, ix);
            let mut wanted: Vec<TabStop> =
                now.iter().copied().filter(|held| !added.iter().any(|new| same_place(new.position, held.position))).collect();
            wanted.extend_from_slice(&added);
            // A file's row with more stops than are read would lose the others when written again.
            if more || wanted.len() > MAX_TAB_STOPS {
                let id = self.doc.shape(at).map_or(0, |shape| shape.id);
                return Err(Problem::failed(format!("shape {id} would hold more than {MAX_TAB_STOPS} tab stops, so nothing was changed")));
            }
            wanted.shared_sort_by(|a, b| a.position.total_cmp(&b.position));
            real |= self.plan_tab_row(sheet, ix, &now, &wanted, local);
        }
        Ok(real)
    }

    /// The `Tabs` rows the markers of a shape's text name, each once (row 0 when it names none).
    fn tab_rows_of(&self, at: &ShapeRef) -> Result<Vec<u32>, Problem> {
        let rows = tab_rows(&shown_parts(self.doc, at));
        if rows.len() > MAX_NAMED_ROWS {
            return Err(too_many_rows());
        }
        Ok(rows)
    }

    /// Plans the row `ix`, which holds `now`, to hold `wanted`, the stops in order of their place. → whether it is to change.
    fn plan_tab_row(&self, sheet: &SheetRef, ix: u32, now: &[TabStop], wanted: &[TabStop], local: &mut Edits) -> bool {
        if now.len() == wanted.len() && now.iter().zip(wanted).all(|(a, b)| a.align == b.align && (a.position - b.position).abs() <= 1.0e-12) {
            return false;
        }
        if wanted.is_empty() {
            let given = (0..MAX_TAB_STOPS).any(|j| self.reader.res.inherits(sheet, &row_addr("Tabs", ix, &format!("Position{j}"))));
            if given {
                local.set_deleted_row(sheet, "Tabs", ix);
            } else {
                local.remove_row(sheet, "Tabs", ix);
            }
            return true;
        }
        // A row of a map of its own, which the model's writer puts in (`Edits::apply`): no node moves here.
        let cells = cells_of(wanted.iter().enumerate().flat_map(|(j, stop)| {
            [
                (CellName::new(&format!("Position{j}")), New::number(stop.position).written_over(None)),
                (CellName::new(&format!("Alignment{j}")), New::whole(stop.align.cell()).written_over(None)),
            ]
        }));
        local.set_revived_row(sheet, "Tabs", ix, cells.into());
        true
    }
}

/// Where a step of Decrease or Increase Indent takes an `IndLeft` of `now` inches, or `None` when it stays: an indent that is no number, one of `MAX_INDENT` or more that
/// is increased, one of 0 or less that is decreased, and **one so large that a quarter inch does not move it** (past about 2^51 inches, and past half the largest number, where its
/// count of quarter inches is no number).
pub(crate) fn indent_to(now: f64, step: Indent) -> Option<f64> {
    // A little under a whole number of steps is that number, so that 0.25 stepped down is 0 and not 0.25 less a hair.
    const FUZZ: f64 = 1.0e-9;
    if !now.is_finite() {
        return None;
    }
    let to = match step {
        Indent::Increase if now < MAX_INDENT => Some((((now / INDENT_STEP + FUZZ).floor() + 1.0) * INDENT_STEP).min(MAX_INDENT)),
        Indent::Decrease if now > FUZZ => Some((((now / INDENT_STEP - FUZZ).ceil() - 1.0) * INDENT_STEP).max(0.0)),
        _ => None,
    };
    to.filter(|to| to.is_finite() && *to != now)
}

/// Whether a cell holds a plain number or nothing: no formula, and not the theme's marker.
fn plain(reader: &Reader<'_, '_>, sheet: &SheetRef, addr: &CellAddr) -> bool {
    let Some(found) = reader.res.resolve(sheet, addr) else { return true };
    let formula = found.formula.cell.is_some_and(|c| matches!(c.formula, FormulaSlot::Local(_)));
    let marker = found.value.cell.and_then(|c| c.value.as_ref()).is_some_and(|v| v.reading() == Reading::Themed);
    !formula && !marker
}

/// The names of the cells a format writes.
fn touched(kind: Kind, f: &TextFormat) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    match kind {
        Kind::Run => {
            if f.font.is_some() {
                out.push("Font");
            }
            if f.size.is_some() {
                out.push("Size");
            }
            if f.bold.is_some() || f.italic.is_some() || f.underline.is_some() || f.case.is_some() {
                out.push("Style");
            }
            if f.case.is_some() {
                out.push("Case");
            }
            if f.strike.is_some() {
                out.push("Strikethru");
            }
            if f.color.is_some() {
                out.push("Color");
            }
            for (name, given) in [
                ("Pos", f.position.is_some()),
                ("LangID", f.language.is_some()),
                ("ColorTrans", f.transparency.is_some()),
                ("FontScale", f.scale.is_some()),
                ("Letterspace", f.spacing.is_some()),
            ] {
                if given {
                    out.push(name);
                }
            }
        }
        Kind::Paragraph => {
            if f.align.is_some() {
                out.push("HorzAlign");
            }
            if f.bullet.is_some() {
                out.extend(["Bullet", "IndLeft", "IndFirst"]);
            }
            if f.indent.is_some() && f.bullet.is_none() {
                out.push("IndLeft");
            }
            if f.direction.is_some() {
                out.push("Flags");
            }
            for (name, given) in [
                ("IndLeft", f.ind_left.is_some()),
                ("IndFirst", f.ind_first.is_some()),
                ("IndRight", f.ind_right.is_some()),
                ("SpBefore", f.space_before.is_some()),
                ("SpAfter", f.space_after.is_some()),
                ("SpLine", f.line.is_some()),
                ("BulletStr", f.bullet_chars.is_some()),
                ("BulletFontSize", f.bullet_size.is_some()),
                ("TextPosAfterBullet", f.text_position.is_some()),
            ] {
                if given && !out.contains(&name) {
                    out.push(name);
                }
            }
        }
    }
    out
}

/// What a cell holds for a row that resolves to nothing there: the cell's own default.
fn default_text(name: &str) -> Option<String> {
    match name {
        "Font" | "Style" | "Strikethru" | "Color" => Some("0".to_owned()),
        "Size" => Value::from_number(1.0 / 6.0).map(|v| v.text().to_owned()),
        "HorzAlign" => Some("1".to_owned()),
        "Case" | "Bullet" | "IndLeft" | "IndFirst" | "Flags" => Some("0".to_owned()),
        "Pos" | "ColorTrans" | "Letterspace" | "IndRight" | "SpBefore" | "SpAfter" | "TextPosAfterBullet" => Some("0".to_owned()),
        "FontScale" => Some("1".to_owned()),
        "SpLine" => Some("-1.2".to_owned()),
        "BulletFontSize" => Some("-1".to_owned()),
        "BulletStr" => Some(String::new()),
        _ => None,
    }
}

/// A row written whole holds every cell the command writes, with what its source row resolves to there (the cell's own default
/// when that is nothing). A reader that carries a cell from one run to the next one that does not hold it, as LibreOffice does, then shows the
/// row as it is, and not as the run before it, which is the one the command changed.
fn fill_touched(reader: &Reader<'_, '_>, sheet: &SheetRef, kind: Kind, source: u32, names: &[&'static str], cells: &mut BTreeMap<CellName, Cell>) {
    for name in names {
        if cells.contains_key(*name) {
            continue;
        }
        let text = match reader.val(sheet, &row_addr(kind.section(), source, name)) {
            Val::Num(n) => Value::from_number(n).map(|v| v.text().to_owned()),
            Val::Colour(c) => Some(c.hex()),
            Val::Text(t) => Some(t.to_string()),
            Val::Missing => default_text(name),
        };
        if let Some(text) = text {
            cells.insert(CellName::new(name), Cell::constant(Value::from_text(&text)));
        }
    }
}

#[cfg(test)]
mod indent_tests {
    use super::*;

    /// An indent that a step of a quarter inch does not move stays where it is (a step up from -9E307 inches, or down from 9E307, made its count of quarter inches no
    /// number and came to an infinity, which the write of the cell took for 0; one down from 1E300 gave the same indent back as a step).
    #[test]
    fn an_indent_a_quarter_inch_does_not_move_stays_where_it_is() {
        assert_eq!(indent_to(-8.988466e307, Indent::Increase), None);
        assert_eq!(indent_to(8.988466e307, Indent::Decrease), None);
        assert_eq!(indent_to(f64::MAX, Indent::Decrease), None);
        assert_eq!(indent_to(1.0e300, Indent::Decrease), None);
        assert_eq!(indent_to(-1.0e300, Indent::Increase), None);
        // The indents a step moves move as before.
        assert_eq!(indent_to(0.0, Indent::Increase), Some(0.25));
        assert_eq!(indent_to(0.3, Indent::Increase), Some(0.5));
        assert_eq!(indent_to(99.9, Indent::Increase), Some(100.0));
        assert_eq!(indent_to(-5.0, Indent::Increase), Some(-4.75));
        assert_eq!(indent_to(0.25, Indent::Decrease), Some(0.0));
        assert_eq!(indent_to(150.0, Indent::Decrease), Some(149.75));
        assert_eq!(indent_to(100.0, Indent::Increase), None);
        assert_eq!(indent_to(0.0, Indent::Decrease), None);
    }
}
