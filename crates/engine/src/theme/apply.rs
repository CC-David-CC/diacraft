//! Applying a theme to pages: the part, the page's cells, the shapes that follow it, and the recalculation.
//!
//! **What applying a theme writes**:
//!
//! * **The part.** The theme's part joins the drawing's themes if no part carries its number (`ThemeIndex` is found by `schemeEnum`, never by
//!   a part's place). A part the drawing already holds under that number is used as it is, whoever made it. The writer adds the part to the
//!   package on the next save (`diacraft_vsdx::write`, `themes.rs`).
//! * **The page's cells.** `ThemeIndex`, `ColorSchemeIndex`, `EffectSchemeIndex`, `ConnectorSchemeIndex` and `FontSchemeIndex` of the page sheet
//!   take the theme's number, and `VariationColorIndex` and `VariationStyleIndex` the variant's place (0 to 3). Shapes read them through the
//!   `Theme` style's 65534. "No theme" writes 0 to all seven, which sends every themed cell back to the root style.
//! * **The shapes** ("a new theme rewrites it on the document, its pages and its shapes"). A shape (type `Shape`, to any depth of
//!   groups) with no style of a family, or the root style, follows the `Theme` style for that family, so that a shape DiaCraft drew takes the
//!   theme; a shape with a style of its own keeps it, and a cell a person set on a shape stays set ("standard colours stay put").
//!   **A shape that stands for a shape of a master follows it through the master** (`masters.rs`): the
//!   master's shape is linked to the style and the instance keeps no link of its own, unless linking the master would change a shape the pass
//!   does not theme, and then the instance links the style itself, as every shape did before. A shape that holds its own scheme cell with a plain number (a shape pasted from a drawing with another theme)
//!   takes the new number, unless the matching `Lock...` cell of the Protection section is set (`LockThemeIndex` keeps a new theme from
//!   changing the theme number, and so for colours, effects, connectors and fonts). A lock cell, or a list of layers, that is a formula and no saved
//!   value is what the formula works out to, as the picture reads a cell.
//! * **A shape on a locked layer** (a shape on a locked layer is not edited, and the specifications say nothing of a theme and one):
//!   the theme is the drawing's, so the page's cells are written and the shape draws with what they select, but no link and no cell is written into it (each shape by its own
//!   list); the answer counts the shapes passed over (`Applied::locked`).
//! * **The recalculation** (`affected.rs` of `calc`: what `THEMEVAL` reads of the sheet's theme cells is not followed, and a caller whose edit
//!   changes them sets `Changes::whole_page`): the whole page is worked out again. A cell holding the marker `Themed` is not written by a
//!   recalculation (`commit.rs`): the renderer asks the theme each time it draws, so the new theme shows at once. A cell that holds a number
//!   under a theme formula, as files from other applications do, is written with what the theme gives now.
//! * **Effects or connectors of another scheme** (`theme.effects`, `theme.connectors`) write the page's one selector, give a shape's own number of that
//!   selector the new one, and keep the page's theme in one part that carries the lists it selects (`composite.rs`). No shape begins to follow the style.
//! * **A custom set of the drawing** (`custom.rs`) writes `ColorSchemeIndex` 65535, in the formula that names the set's master, and
//!   `VariationColorIndex` 0, on pages that have a theme; a shape's own colour number follows the page (65534), never a bare 65535, which would name
//!   no master. No shape begins to follow the style but one that waits for the theme (below).
//! * **A colour set** (`color_sets.rs`) is kept on a page that selects a theme in a copy of the page's theme part with the set's colour scheme
//!   (`composite.rs`), and on a page with no theme as a part of its own. On a themed page it writes `ColorSchemeIndex` and `VariationColorIndex`
//!   alone, and rewrites those two cells alone in a shape that holds numbers of its own; the theme's other numbers and its style variant stay, and no shape begins to follow the style but one that waits for the theme (below).
//!   On a page with no theme it writes its number in all five scheme cells, as a theme does.
//! * **An embellishment level** (`theme.embellishment`) is the page sheet's `EmbellishmentIndex` alone: 0 for the level of the page's style variant, 1, 2 or 3. A shape that
//!   holds a level of its own keeps it, and nothing is written into a shape.
//!
//! * **A shape that Remove Theme took the theme off** (`remove.rs`: it holds the eight cells of [`super::remove::REMOVED_CELLS`] as a plain 0) is given them back to the page by a theme,
//!   a variant, a colour set, effects or connectors: the eight are **taken away**, and its numbers are not rewritten. A theme lock keeps them, and so does a locked layer. A new shape made to
//!   follow the theme ([`new_shapes`]) is no such command.
//!
//! **A new shape** ([`new_shapes`]) follows the page's theme while the person's Apply Theme to New Shapes is on and keeps its own look while it is off. A shape of a
//! master made while it was off waits for the theme: a later theme, variant or colour set gives it the page's colour scheme and has it follow the style.
//!
//! **Bounded.** The walk of a page is one iterative pass over at most `MAX_SHAPES_PER_PAGE` shapes, no deeper than the model allows; a page
//! with more than [`MAX_THEMED_SHAPES`] shapes to change is refused whole, with the document as it was.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_calc::{Budget, Changes, Since};
use diacraft_doc::{
    Cell, CellAddr, CellEdit, CellWrite, Document, FormulaSlot, Links, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Owner, Resolver, SchemeId, Shape,
    ShapeList, ShapeRef, ShapeType, SheetRef, Theme, Value, WriteOrigin,
};
use diacraft_vsdx::{MAX_THEME_BYTES, MAX_THEMES, read_theme_part};

use super::catalogue::{CatalogueTheme, by_scheme};
use super::color_sets::ColorSet;
use super::composite::{ListKind, ensure_composite};
use super::custom::{COLOUR_CELL, CUSTOM_SCHEME, colour_formula, ensure_set_part, set_by_master, set_of_page};
use super::masters::{Census, Families, MasterShape, Masters, can_follow, drop_raw_links, family, family_mut, from_odg, master_shape};
use super::remove::{REMOVED_CELLS, holds_removed};
use super::schemes::OfferedScheme;
use super::style::{Base, ensure_theme_style, theme_style_id};
use crate::calc_index::commit_changed;
use crate::draw::worked::Worked;
use crate::draw::{Problem, require_page, shape_mut};

/// The most shapes of one page a theme is applied to in one command. A page near the model's cap of a million shapes takes a theme a part at a
/// time, which no command offers; the cost is measured in `tests/it/theme_cost.rs`.
pub const MAX_THEMED_SHAPES: usize = 200_000;

/// The most shapes [`follow_page_theme_refs`] makes follow the theme in one call: a colour of the theme put on a selection (`formatting::MAX_PICK_SHAPES`, the same number).
pub const MAX_FOLLOWED_SHAPES: usize = 10_000;

thread_local! {
    /// What the passes that make shapes follow the page's theme did on this thread, counted so that a test holds a cost without a clock ([`follow_work`]).
    static FOLLOW_WORK: std::cell::Cell<FollowWork> = const { std::cell::Cell::new(FollowWork { page_walks: 0, shapes_planned: 0, master_walks: 0 }) };
}

/// What the passes that make shapes follow the page's theme did since [`reset_follow_work`], on this thread: the walks of a whole page they made to find a shape by its `ID`, and the shapes
/// they planned an edit for. **A pass for a set of shapes the caller has the places of makes no walk of the page** (`follow_page_theme_refs`); a pass for one shape by its `ID`
/// (`follow_page_theme`, for a shape that a command has just put on the page) makes one. **A walk of the drawing for the other shapes of the masters** (`master_walks`) is
/// made only when a master's shape is still to follow the style: a shape dropped from a master the theme reaches already makes none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FollowWork {
    pub page_walks: u64,
    pub shapes_planned: u64,
    pub master_walks: u64,
}

/// What the theme-following passes did on this thread since the last [`reset_follow_work`].
pub fn follow_work() -> FollowWork {
    FOLLOW_WORK.with(std::cell::Cell::get)
}

/// Starts the count of [`follow_work`] again.
pub fn reset_follow_work() {
    FOLLOW_WORK.with(|c| c.set(FollowWork::default()));
}

fn note_follow(walks: u64, planned: usize) {
    FOLLOW_WORK.with(|c| {
        let was = c.get();
        c.set(FollowWork {
            page_walks: was.page_walks.saturating_add(walks),
            shapes_planned: was.shapes_planned.saturating_add(u64::try_from(planned).unwrap_or(u64::MAX)),
            master_walks: was.master_walks,
        });
    });
}

fn note_master_walk() {
    FOLLOW_WORK.with(|c| {
        let was = c.get();
        c.set(FollowWork { master_walks: was.master_walks.saturating_add(1), ..was });
    });
}

/// The cells of a page, a style or a shape that select a theme, in the order of [`Selection::numbers`]: the theme, the colour scheme, the effect
/// scheme, the connector scheme, the font scheme, the colour variant and the style variant.
pub const SELECTORS: [&str; 7] =
    ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex", "VariationColorIndex", "VariationStyleIndex"];

/// The `Lock...` cells of the Protection section that keep a new theme from changing each of [`SELECTORS`]; a shape holds a cell when any of its locks is on. The
/// variants follow the colours and the effects they pick among (our reading: no document says which of those locks a variant answers to) **and `LockVariation`**
/// (it bars the theme variant from being changed, so a variant chosen for the page skips a shape that
/// holds it even when the two theme locks are off).
const LOCKS: [&[&str]; 7] = [
    &["LockThemeIndex"],
    &["LockThemeColors"],
    &["LockThemeEffects"],
    &["LockThemeConnectors"],
    &["LockThemeFonts"],
    &["LockThemeColors", "LockVariation"],
    &["LockThemeEffects", "LockVariation"],
];

/// Which of [`SELECTORS`] a command rewrites in a shape that holds a number of its own: all of them for a theme.
const EVERY_SELECTOR: [bool; 7] = [true; 7];

/// And for a colour set on a themed page the colour scheme and the colour variant alone.
const COLOUR_SELECTORS: [bool; 7] = [false, true, false, false, false, true, false];

/// The number of a scheme cell that says the page's applies.
const FOLLOW_PAGE: u32 = 65_534;

/// What a page's sheet selects: the seven cells of [`SELECTORS`], 0 where the page holds none or one that is not a whole number.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    pub theme: u32,
    pub colours: u32,
    pub effects: u32,
    pub connectors: u32,
    pub fonts: u32,
    pub variation_colours: u32,
    pub variation_styles: u32,
}

impl Selection {
    /// The seven numbers, in the order of [`SELECTORS`].
    pub fn numbers(&self) -> [u32; 7] {
        [self.theme, self.colours, self.effects, self.connectors, self.fonts, self.variation_colours, self.variation_styles]
    }

    fn from_numbers(n: [u32; 7]) -> Selection {
        Selection { theme: n[0], colours: n[1], effects: n[2], connectors: n[3], fonts: n[4], variation_colours: n[5], variation_styles: n[6] }
    }

    /// Whether the page selects a theme: its theme number and its colour scheme are above 0.
    pub fn is_themed(&self) -> bool {
        self.theme > 0 && self.colours > 0
    }
}

/// A whole number a cell value reads as, for a selector.
fn whole(value: &Value) -> Option<u32> {
    let n = value.number()?;
    (n.is_finite() && n >= 0.0 && n.fract() == 0.0 && n <= f64::from(u32::MAX)).then_some(n as u32)
}

/// What page `page` selects; `None` for a page that is not there.
pub fn selection_of(doc: &Document, page: u32) -> Option<Selection> {
    let sheet = &doc.page(page)?.sheet;
    let read = |name: &str| sheet.cell(name).and_then(|c| c.value.as_ref()).and_then(whole).unwrap_or(0);
    Some(Selection::from_numbers(SELECTORS.map(read)))
}

/// What a command applies.
#[derive(Clone, Copy, Debug)]
pub enum Choice {
    /// No theme: every selector 0.
    None,
    /// A theme of the catalogue and the variant (0 to 3) of both its colours and its styles.
    Theme(&'static CatalogueTheme, u8),
    /// A colour set: the colours of the pages, and for a page with no theme the set's whole part.
    Colors(&'static ColorSet),
    /// A custom set of the drawing, by the `ID` of its master. Only a page with a theme takes it.
    Custom(u32),
}

/// What an application did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Applied {
    /// The pages that were worked on, in the order given.
    pub pages: Vec<u32>,
    /// The pages whose cells or shapes changed.
    pub changed_pages: Vec<u32>,
    /// How many times a shape now follows the `Theme` style for a family it did not.
    pub links_made: usize,
    /// How many scheme cells local to a shape were given the page's numbers.
    pub cells_rewritten: usize,
    /// Whether the theme's part was added to the drawing.
    pub part_added: bool,
    /// Whether the `Theme` style was made, or filled in (a style of that name with no cell, which another program's save leaves).
    pub style_added: bool,
    /// How many shapes on a locked layer were passed over: a link or a cell would have been written into them.
    pub locked: usize,
    /// How many shapes that are not on a locked layer hold a number of their own that a theme lock kept (`Lock...Theme...`, `LockVariation`), whole or in part.
    pub theme_locked: usize,
}

impl Applied {
    /// Whether anything changed.
    pub fn changed(&self) -> bool {
        !self.changed_pages.is_empty() || self.part_added || self.style_added
    }
}

/// What a family (line, fill, text) of a shape is to do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Follow {
    /// Nothing: it follows the style already, or a style of its own.
    #[default]
    Nothing,
    /// The shape links the `Theme` style itself: it stands for no shape of a master.
    Own,
    /// The master's shape the shape stands for follows the `Theme` style, and the shape keeps no link of its own: a link to the root or to the style it holds is taken off
    /// Where the master's shape cannot follow (`masters.rs`), the shape links the style itself, as [`Follow::Own`]. `starts`: the shape did not follow the
    /// style before (it held no link, or the root), which is what the answer counts; a shape that linked the style itself already only gives its link to the master.
    Master { starts: bool },
}

/// What a family of a shape does, from its own link and, for a shape that stands for a shape of a master, that shape's link (`theirs`); `theme` is the `Theme` style. A family with
/// no style or the root, of its own and from the master's shape, follows the style (a master that links a style of its own, or the style already, gives the shape that style: the
/// shape's own link would outrank the master's); a shape that links the style itself over a master's shape that does not, or does, gives the master the link.
fn decide(own: Option<u32>, theirs: Option<Option<u32>>, theme: u32) -> Follow {
    let root = |link: Option<u32>| matches!(link, None | Some(0));
    match theirs {
        None if root(own) => Follow::Own,
        None => Follow::Nothing,
        Some(theirs) if root(own) && root(theirs) => Follow::Master { starts: true },
        Some(theirs) if own == Some(theme) && (root(theirs) || theirs == Some(theme)) => Follow::Master { starts: false },
        Some(_) => Follow::Nothing,
    }
}

/// What to do to one shape.
#[derive(Debug, Default)]
struct ShapeEdit {
    path: Vec<u32>,
    /// What each family (line, fill, text) does.
    families: [Follow; 3],
    /// The shape of a master the shape stands for, and that shape's links as the plan found them.
    stands: Option<MasterShape>,
    theirs: Links,
    /// The scheme cells to give a number, as (place in [`SELECTORS`], the number).
    selectors: Vec<(usize, u32)>,
    /// The shape has no theme because Remove Theme took it off: the eight cells go away.
    restore: bool,
}

/// A theme part's id of one of its five components.
type ComponentId = fn(&Theme) -> &Option<SchemeId>;

/// Whether the drawing holds `number` as the component `id` of some part.
fn holds(doc: &Document, id: ComponentId, number: u32) -> bool {
    doc.themes.iter().any(|t| id(t).as_ref().is_some_and(|i| i.scheme_enum == number))
}

/// Whether the drawing holds `number` as a theme and as each of its four schemes: what a page whose five cells all hold it reads.
fn holds_whole(doc: &Document, number: u32) -> bool {
    let components: [ComponentId; 5] =
        [|t| &t.theme_scheme_id, |t| &t.color_scheme_id, |t| &t.font_scheme_id, |t| &t.effect_scheme_id, |t| &t.connector_scheme_id];
    components.into_iter().all(|id| holds(doc, id, number))
}

/// The part of the drawing a theme of the catalogue is: its part joins the drawing's themes when the drawing does not hold the theme's number as a theme and as each of its
/// four schemes. A copy a page's colours, effects or connectors were kept in (`composite.rs`) carries the theme's number and another scheme's, so a drawing that holds only such a copy
/// is given the theme's own part again. `true` if it was added.
fn ensure_part(doc: &mut Document, theme: &CatalogueTheme) -> Result<bool, Problem> {
    if holds_whole(doc, theme.scheme()) {
        return Ok(false);
    }
    add_theme_part(doc, &theme.bytes)
}

/// Gives the drawing what a page that selects `now` reads the colours of `set` from. `true` if a part was added.
///
/// * A page with no theme takes the set whole, with every number of its cells the set's, so it needs the set's own part: a copy of a theme with the set's colours carries the set's number
///   as its colour scheme alone. A part the drawing holds under the number as all five is used as it is, whoever made it.
/// * A page with a theme takes a copy of its theme's part with the set's colour scheme (`composite.rs`), or a part the drawing holds with the same numbers. A page that holds the set
///   already is given nothing, whichever form the drawing keeps it in: neither a save nor the same set again converts the older form.
/// * A drawing that holds no part of the page's theme has none to copy: the set's own part answers the page's colour number.
fn ensure_colour_part(doc: &mut Document, set: &ColorSet, now: Selection) -> Result<bool, Problem> {
    let number = set.scheme();
    if !now.is_themed() {
        return if holds_whole(doc, number) { Ok(false) } else { add_theme_part(doc, &set.theme.bytes) };
    }
    let target = Selection { colours: number, variation_colours: 0, ..now };
    let held = holds(doc, |t| &t.color_scheme_id, number);
    if target == now && held {
        return Ok(false);
    }
    if by_scheme(now.theme).is_none() && !holds(doc, |t| &t.theme_scheme_id, now.theme) {
        return if held { Ok(false) } else { add_theme_part(doc, &set.theme.bytes) };
    }
    ensure_composite(doc, now, target, None)
}

/// Adds the part `bytes` to the drawing's themes, under the next neutral name, within the caps a reader keeps.
pub(super) fn add_theme_part(doc: &mut Document, bytes: &[u8]) -> Result<bool, Problem> {
    if doc.themes.len() >= MAX_THEMES {
        return Err(Problem::failed(format!("a drawing holds at most {MAX_THEMES} themes")));
    }
    let held = doc.themes.iter().fold(0_u64, |sum, t| sum.saturating_add(t.bytes.len() as u64));
    if held.saturating_add(bytes.len() as u64) > MAX_THEME_BYTES {
        return Err(Problem::failed(format!("the drawing's themes would pass {MAX_THEME_BYTES} bytes")));
    }
    // The least number no theme part is named with. **The name is neutral**, `theme<n>.xml`, and is no package's path: a VSDX save names a part it adds itself (`vsdx::write::themes`:
    // "whatever name the model gave it"), so its package is the same whatever this name is, and the document file of an `.odg` writes the name as it is, where the folder of a VSDX
    // package would name the product in a file that is not its format. A theme read from a file keeps the name the file gave it.
    let taken: Vec<String> = doc.themes.iter().map(|t| t.part.to_ascii_lowercase()).collect();
    let part = (1..)
        .map(|n: u32| format!("theme{n}.xml"))
        .find(|name| !taken.contains(name))
        .ok_or_else(|| Problem::failed("no theme part name is left"))?;
    doc.themes.push(Arc::new(read_theme_part(&part, bytes)));
    Ok(true)
}

/// Whether a `Lock...` cell of a shape is set: the cell, found along the shape's masters and styles, holds a number other than 0.
pub(super) fn locked(resolver: &Resolver<'_>, worked: &Worked<'_>, at: &ShapeRef, lock: &str) -> bool {
    let (sheet, addr) = (SheetRef::Shape(at.clone()), CellAddr::direct(lock));
    resolver.resolve(&sheet, &addr).and_then(|found| worked.number_of(&sheet, &addr, &found)).is_some_and(|n| n != 0.0)
}

/// What planning the edits of a page, or of one shape and its members, holds.
struct Planner<'a> {
    doc: &'a Document,
    page: u32,
    /// What the page selects after the command.
    target: [u32; 7],
    /// The selectors a shape's own number is rewritten in.
    rewrite: [bool; 7],
    /// The `Theme` style to follow, if a shape is to follow one.
    style: Option<u32>,
    /// With no `style`: the `Theme` style that a shape waiting for the theme takes up ([`Planner::shape`]).
    wake: Option<u32>,
    /// A theme command on a page: a shape Remove Theme took the theme off is given back to it.
    restores: bool,
    /// Made when a shape has a number of its own to change, once.
    resolver: Option<Resolver<'a>>,
    /// The masters the shapes stand for, each indexed when first needed.
    masters: Masters,
    plan: Vec<ShapeEdit>,
    /// The masters' shapes and families that a shape on a locked layer reads through (it holds no link of its own for the family): linked, they would change it.
    held: Families,
    /// The shapes walked.
    seen: usize,
    /// The page's locked layers and what reading the shapes' lists cost, and how many shapes on them were passed over.
    locks: crate::draw::layers::Locks,
    locked: usize,
    /// How many shapes a theme lock kept a number of their own from (a shape on a locked layer counts in `locked` alone).
    theme_locked: usize,
    /// The reader of the cells that hold a formula and no saved value, one for the plan: lock cells and lists of layers.
    worked: Worked<'a>,
}

impl<'a> Planner<'a> {
    fn new(doc: &'a Document, page: u32, target: [u32; 7], style: Option<u32>) -> Planner<'a> {
        Planner {
            doc,
            page,
            target,
            rewrite: EVERY_SELECTOR,
            style,
            wake: None,
            restores: false,
            resolver: None,
            masters: Masters::default(),
            plan: Vec::new(),
            held: Families::new(),
            seen: 0,
            locks: crate::draw::layers::Locks::default(),
            locked: 0,
            theme_locked: 0,
            worked: Worked::new(doc),
        }
    }

    /// The edits one shape needs, added to the plan.
    fn shape(&mut self, path: &[u32], shape: &Shape, master: Option<u32>) -> Result<(), Problem> {
        // A deleted-member marker is no shape, and nothing is written into it.
        if shape.del {
            return Ok(());
        }
        // A shape draws: not a group (its members do), a guide or a picture. A shape with no `Type` is read as a shape
        // (the missing type is seen with `Del`, and a hand-written part may leave it out).
        let draws = matches!(shape.kind, ShapeType::Shape | ShapeType::Unspecified);
        // A group that waits for the theme with a colour scheme of its own is given the page's again, and nothing else: it follows no style.
        let waits = !draws && self.is_waiting_group(shape, master);
        // A shape Remove Theme took the theme off, a group among them, is given back to a theme command's page: its eight cells go away and no number of them is rewritten.
        let removed = self.restores && holds_removed(shape);
        if !draws && !waits && !removed {
            return Ok(());
        }
        let own = shape.sheet.links;
        let stood = self.masters.stands_for(self.doc, shape, master);
        // A shape read from an `.odg` follows the theme by links of its own (`masters::from_odg`): its file says the style it follows as its automatic style's parent.
        let through = if from_odg(shape) { None } else { stood.clone() };
        let families = match self.style {
            Some(theme) if theme != 0 && draws => {
                let theirs = through.as_ref().map(|(_, links)| *links);
                [0, 1, 2].map(|f| decide(family(own, f), theirs.map(|links| family(links, f)), theme))
            }
            _ => [Follow::Nothing; 3],
        };
        let (stands, theirs) = match through {
            Some((at, links)) => (Some(at), links),
            None => (None, Links::default()),
        };
        let mut edit = ShapeEdit { path: path.to_vec(), families, stands, theirs, ..ShapeEdit::default() };
        for (i, name) in SELECTORS.iter().enumerate() {
            if removed || self.rewrite.get(i) != Some(&true) {
                continue;
            }
            let Some(cell) = shape.sheet.cell(name) else { continue };
            let Some(now) = cell.value.as_ref().and_then(whole) else { continue };
            // A number of its own: not the page's (65534), not a custom scheme (65535), not a formula's, and not what the page selects already.
            if now == 65_534 || now == 65_535 || cell.formula != FormulaSlot::Absent {
                continue;
            }
            if let Some(&number) = self.target.get(i) {
                // A custom set's number says that the cell's formula names a master: a shape that is to take it follows the page.
                let number = if (i == 1 && number == CUSTOM_SCHEME) || (waits && number != 0) { FOLLOW_PAGE } else { number };
                if now != number {
                    edit.selectors.push((i, number));
                }
            }
        }
        let mut kept_by_theme_lock = false;
        if removed || !edit.selectors.is_empty() {
            // Locks are looked up only for a shape that has a number of its own to change: most have none.
            let doc = self.doc;
            let resolver = self.resolver.get_or_insert_with(|| {
                #[cfg(test)]
                tests::RESOLVERS_MADE.with(|c| c.set(c.get() + 1));
                Resolver::new(doc)
            });
            let at = ShapeRef { owner: Owner::Page(self.page), path: path.to_vec() };
            let worked = &self.worked;
            if removed {
                // Any of the theme locks keeps the shape as Remove Theme left it.
                kept_by_theme_lock = LOCKS.iter().flat_map(|locks| locks.iter()).any(|lock| locked(resolver, worked, &at, lock));
                edit.restore = !kept_by_theme_lock;
            } else {
                let asked = edit.selectors.len();
                edit.selectors.retain(|(i, _)| LOCKS.get(*i).is_none_or(|locks| !locks.iter().any(|lock| locked(resolver, worked, &at, lock))));
                kept_by_theme_lock = edit.selectors.len() < asked;
            }
        }
        // A shape made while Apply Theme to New Shapes was off waits with its own `ColorSchemeIndex` 0 over a shape of a master. A command that gives it a colour scheme
        // again has it follow the style too, though it has no other shape begin to (the owner's ruling of 2026-12-08).
        if let Some(theme) = self.wake
            && draws
            && edit.stands.is_some()
            && edit.selectors.iter().any(|(i, _)| SELECTORS.get(*i) == Some(&COLOUR_SCHEME))
            && shape.sheet.cell(COLOUR_SCHEME).and_then(|c| c.value.as_ref()).and_then(whole) == Some(0)
        {
            edit.families = [0, 1, 2].map(|f| decide(family(own, f), Some(family(edit.theirs, f)), theme));
        }
        if edit.restore || edit.families.iter().any(|f| *f != Follow::Nothing) || !edit.selectors.is_empty() {
            // A shape on a locked layer is not written into: passed over, and counted. Its list is read only when it has something to change. **The master's
            // shape it reads a family through is held as it is**: linked, it would change the look of the shape the theme passes over.
            let page = self.page;
            let at = || SheetRef::Shape(ShapeRef { owner: Owner::Page(page), path: path.to_vec() });
            if self.locks.of(&self.worked, page, shape, at)?.is_some() {
                self.locked = self.locked.saturating_add(1);
                if draws && let Some((at, _)) = &stood {
                    let held = self.held.entry(at.clone()).or_default();
                    for (f, h) in held.iter_mut().enumerate() {
                        *h |= family(own, f).is_none();
                    }
                }
                return Ok(());
            }
            if self.plan.len() >= MAX_THEMED_SHAPES {
                return Err(Problem::failed(format!("a theme is applied to at most {MAX_THEMED_SHAPES} shapes of a page at a time")));
            }
            self.plan.push(edit);
        }
        if kept_by_theme_lock {
            self.theme_locked = self.theme_locked.saturating_add(1);
        }
        Ok(())
    }

    /// Whether `shape` is a group that asks the theme for itself ([`asks_for_itself`]) and waits for it: it holds a plain 0 as its own colour scheme ([`keep_own_look`]).
    fn is_waiting_group(&mut self, shape: &Shape, master: Option<u32>) -> bool {
        shape.kind == ShapeType::Group
            && shape.sheet.cell(COLOUR_SCHEME).and_then(|c| c.value.as_ref()).and_then(whole) == Some(0)
            && self.masters.stands_for(self.doc, shape, master).is_some_and(|(at, _)| master_shape(self.doc, &at).is_some_and(asks_for_itself))
    }

    /// Plans every shape of `list` and everything in them, in document order. `prefix` is the path of the list (the page's is empty) and `master` the
    /// master of the nearest ancestor that has one. One iterative pass, no deeper than the model allows and at most [`MAX_SHAPES_PER_PAGE`] shapes.
    fn walk(&mut self, list: &'a ShapeList, prefix: &[u32], master: Option<u32>) -> Result<(), Problem> {
        // The list being walked, the place of the next shape in it and the master in force there: one frame for each level.
        let mut stack: Vec<(&'a ShapeList, usize, Option<u32>)> = vec![(list, 0, master)];
        let mut path: Vec<u32> = prefix.to_vec();
        while let Some(frame) = stack.last_mut() {
            let (list, at, master) = *frame;
            let Some(shape) = list.get(at) else {
                stack.pop();
                continue;
            };
            frame.1 = at.saturating_add(1);
            self.seen = self.seen.saturating_add(1);
            if self.seen > MAX_SHAPES_PER_PAGE {
                return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
            }
            let depth = stack.len();
            path.truncate(prefix.len().saturating_add(depth).saturating_sub(1));
            path.push(u32::try_from(at).unwrap_or(u32::MAX));
            self.shape(&path, shape, master)?;
            if prefix.len().saturating_add(depth) < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
                stack.push((&shape.children, 0, shape.master.or(master)));
            }
        }
        Ok(())
    }
}

/// What planning a page found: the shapes that need an edit, in document order, how many shapes on a locked layer it passed over, and the masters' shapes those
/// read through.
struct PagePlan {
    page: u32,
    plan: Vec<ShapeEdit>,
    locked: usize,
    theme_locked: usize,
    held: Families,
}

/// The shapes of page `page` that need an edit ([`PagePlan`]). A shape's own scheme cell is rewritten where `rewrite` says, and `wake` is the style a shape that waits for the theme takes
/// up when `style` names none.
fn plan_page(doc: &Document, page: u32, target: [u32; 7], style: Option<u32>, rewrite: [bool; 7], wake: Option<u32>) -> Result<PagePlan, Problem> {
    let top = &doc.page(page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?.shapes;
    let mut planner = Planner::new(doc, page, target, style);
    planner.rewrite = rewrite;
    planner.wake = wake;
    planner.restores = true;
    planner.walk(top, &[], None)?;
    Ok(PagePlan { page, plan: planner.plan, locked: planner.locked, theme_locked: planner.theme_locked, held: planner.held })
}

/// **Which masters' shapes follow the `Theme` style `theme` for a family** (`masters.rs`): those the plans have a shape follow the style through, that do not link it
/// already, and that can follow it without changing a shape the plans do not theme. `covered` are the pages whose every shape was planned (a theme's pages): their shapes that the
/// plans pass over are the plans' `held`, and the other pages are walked once, only when a master's shape is still to be linked.
fn through_masters(doc: &Document, plans: &[PagePlan], covered: &[u32], theme: u32) -> Families {
    let mut wanted = Families::new();
    let mut themed: HashSet<(u32, Vec<u32>)> = HashSet::new();
    let mut held = Families::new();
    for plan in plans {
        for (at, families) in &plan.held {
            let all = held.entry(at.clone()).or_default();
            for (a, h) in all.iter_mut().zip(families) {
                *a |= *h;
            }
        }
        for edit in &plan.plan {
            let Some(at) = &edit.stands else { continue };
            let mut through = false;
            for (f, follow) in edit.families.iter().enumerate() {
                if matches!(follow, Follow::Master { .. }) {
                    through = true;
                    if family(edit.theirs, f) != Some(theme)
                        && let Some(w) = wanted.entry(at.clone()).or_default().get_mut(f)
                    {
                        *w = true;
                    }
                }
            }
            if through && !covered.contains(&plan.page) {
                themed.insert((plan.page, edit.path.clone()));
            }
        }
    }
    if wanted.is_empty() {
        return wanted;
    }
    note_master_walk();
    can_follow(doc, Census { wanted, covered, held: &held, themed })
}

/// Makes the shape `id` that a command has just put on `page`, and the shapes inside it, follow the page's theme ("Apply theme to new
/// shapes": on by default): a shape with no style of its own, or the root style, for a family follows the `Theme` style for it,
/// as [`apply`] makes the shapes of a page follow it. Nothing is done when the page selects no theme or the drawing has no `Theme` style (a page of
/// a file that selects a theme and holds no such style is left as the file has it), or when the shape is not there. The dropped, drawn and
/// connecting commands call it inside their own edit, so the links are part of their one undo step.
pub fn follow_page_theme(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let Some(selection) = selection_of(doc, page).filter(Selection::is_themed) else { return Ok(()) };
    let Some(style) = theme_style_id(doc).filter(|s| *s != 0) else { return Ok(()) };
    let plan = {
        // One search for the shape by its `ID`, of the session's index of the page.
        note_follow(1, 0);
        let Some(at) = crate::draw::page_index::find_shape(doc, page, id) else { return Ok(()) };
        let Some(shape) = doc.shape(&at) else { return Ok(()) };
        let mut planner = Planner::new(doc, page, selection.numbers(), Some(style));
        // A shape just put on the page is at its top level: no ancestor has a master.
        planner.shape(&at.path, shape, None)?;
        planner.walk(&shape.children, &at.path, shape.master)?;
        note_follow(0, planner.seen.saturating_add(1));
        PagePlan { page, plan: planner.plan, locked: planner.locked, theme_locked: planner.theme_locked, held: planner.held }
    };
    let follows = through_masters(doc, std::slice::from_ref(&plan), &[], style);
    super::masters::link(doc, &follows, style)?;
    carry_out(doc, page, &plan.plan, Some(style), &follows)?;
    // A colour the shape's master gives by a formula of `THEMEVAL` is the theme's now (`new_colours.rs`).
    super::new_colours::settle(doc, page, id)
}

/// [`follow_page_theme`] for **every top-level shape a command just put on `page`** (a drop whose edit makes more than the shape dropped, as a Gantt chart makes its rows and
/// columns and a timeline its parts, instances of other masters of the stencil): **one pass**, one planner for all of them and one look at the masters, so that the instances of one master
/// among them follow the theme through it together, and a later drop of that master finds none of them unthemed (`masters::can_follow`). One shape is [`follow_page_theme`] itself. Each
/// shape is found by its `ID` in the session's index of the page; one the page does not hold is passed over.
pub fn follow_page_theme_all(doc: &mut Document, page: u32, ids: &[u32]) -> Result<(), Problem> {
    let [one] = ids else { return follow_all(doc, page, ids) };
    follow_page_theme(doc, page, *one)
}

/// [`follow_page_theme_all`] for none or several shapes.
fn follow_all(doc: &mut Document, page: u32, ids: &[u32]) -> Result<(), Problem> {
    let Some(selection) = selection_of(doc, page).filter(Selection::is_themed) else { return Ok(()) };
    let Some(style) = theme_style_id(doc).filter(|s| *s != 0) else { return Ok(()) };
    if ids.len() > MAX_FOLLOWED_SHAPES {
        return Err(Problem::failed(format!(
            "a command puts at most {MAX_FOLLOWED_SHAPES} shapes on a themed page at a time; this one made {}",
            ids.len()
        )));
    }
    let plan = {
        let mut planner = Planner::new(doc, page, selection.numbers(), Some(style));
        for id in ids {
            note_follow(1, 0);
            let Some(at) = crate::draw::page_index::find_shape(doc, page, *id) else { continue };
            let Some(shape) = doc.shape(&at) else { continue };
            // A shape just put on the page is at its top level: no ancestor has a master.
            planner.shape(&at.path, shape, None)?;
            planner.walk(&shape.children, &at.path, shape.master)?;
            planner.seen = planner.seen.saturating_add(1);
        }
        note_follow(0, planner.seen);
        PagePlan { page, plan: planner.plan, locked: planner.locked, theme_locked: planner.theme_locked, held: planner.held }
    };
    let follows = through_masters(doc, std::slice::from_ref(&plan), &[], style);
    super::masters::link(doc, &follows, style)?;
    carry_out(doc, page, &plan.plan, Some(style), &follows)?;
    // A colour a shape's master gives by a formula of `THEMEVAL` is the theme's now (`new_colours.rs`).
    for id in ids {
        super::new_colours::settle(doc, page, *id)?;
    }
    Ok(())
}

/// The master of the nearest ancestor of the shape at `path` that has one, found by going down the path once (`None` for a shape at the top of the page): what [`Planner::shape`] needs to find the
/// links a member of a master's group inherits. It costs the depth of the path, which the model bounds.
fn ancestor_master(doc: &Document, page: u32, path: &[u32]) -> Option<u32> {
    let mut list = &doc.page(page)?.shapes;
    let mut master = None;
    for step in path.split_last().map_or(&[][..], |(_, ancestors)| ancestors) {
        let shape = list.get(usize::try_from(*step).ok()?)?;
        master = shape.master.or(master);
        list = &shape.children;
    }
    master
}

/// Makes the shapes at `refs` (places on `page` the caller already has) follow the page's theme, as [`follow_page_theme`] makes one shape: **one pass, one planner and one resolver for all of
/// them, and no walk of the page to find a shape by its `ID`** (the shapes are where `refs` say). A theme colour or Use Default asks for it (`formatting`): the formula of such a cell is
/// answered by the page's theme only for a shape that reads it.
///
/// **Bounded:** at most [`MAX_FOLLOWED_SHAPES`] shapes, refused in words before the first is looked at, and the plan is held to [`MAX_THEMED_SHAPES`] as a theme's is. Each shape costs the depth of its
/// path (its ancestors' masters) and one look at its own links, and a master is indexed once however many shapes are its instances (`Planner::inherited`). The shapes planned are counted
/// ([`follow_work`]). Nothing is done where the page selects no theme or the drawing has no `Theme` style, and a place that is no shape is passed over.
pub fn follow_page_theme_refs(doc: &mut Document, page: u32, refs: &[ShapeRef]) -> Result<(), Problem> {
    let Some(selection) = selection_of(doc, page).filter(Selection::is_themed) else { return Ok(()) };
    let Some(style) = theme_style_id(doc).filter(|s| *s != 0) else { return Ok(()) };
    if refs.len() > MAX_FOLLOWED_SHAPES {
        return Err(Problem::failed(format!(
            "a colour of the theme is put on at most {MAX_FOLLOWED_SHAPES} shapes at a time; {} were named: pick it for fewer, or apply the theme to the page (a theme gives its shapes its own colours without a pick)",
            refs.len()
        )));
    }
    let plan = {
        let mut planner = Planner::new(doc, page, selection.numbers(), Some(style));
        for at in refs {
            let Some(shape) = doc.shape(at) else { continue };
            planner.seen = planner.seen.saturating_add(1);
            planner.shape(&at.path, shape, ancestor_master(doc, page, &at.path))?;
        }
        note_follow(0, planner.seen);
        PagePlan { page, plan: planner.plan, locked: planner.locked, theme_locked: planner.theme_locked, held: planner.held }
    };
    let follows = through_masters(doc, std::slice::from_ref(&plan), &[], style);
    super::masters::link(doc, &follows, style)?;
    carry_out(doc, page, &plan.plan, Some(style), &follows)?;
    Ok(())
}

/// The cell that says which colour scheme a shape reads.
const COLOUR_SCHEME: &str = "ColorSchemeIndex";

/// What a command that has just made the shapes `ids` on `page` does with the page's theme, inside its own edit. With `follow`, the person's Apply Theme to New Shapes, they follow it
/// ([`follow_page_theme_all`]). Without it they keep their own look: no link is written, and a shape that stands for a shape of a master says it reads no colour
/// scheme, because the theme would reach it through its master.
pub fn new_shapes(doc: &mut Document, page: u32, ids: &[u32], follow: bool) -> Result<(), Problem> {
    if follow { follow_page_theme_all(doc, page, ids) } else { keep_own_look(doc, page, ids) }
}

/// Whether a shape of a master is a group that asks the page's theme for itself: a group follows no style, and the page's number (65534) in its own `ColorSchemeIndex` is how its words
/// read the theme (a UML classifier's name). Such a number is no theme of the master's own, so a new shape that is to keep its own look is given a 0 over it.
fn asks_for_itself(theirs: &Shape) -> bool {
    theirs.kind == ShapeType::Group && theirs.sheet.cell(COLOUR_SCHEME).and_then(|c| c.value.as_ref()).and_then(whole) == Some(FOLLOW_PAGE)
}

/// Keeps the page's theme off the new shapes `ids` and the shapes inside them: each that stands for a shape of a master, where neither it nor that shape holds a `ColorSchemeIndex`, holds
/// its own 0, which reads as no theme for colours, formats and fonts. A group that asks the theme for itself
/// ([`asks_for_itself`]) counts as holding none. A shape with no master reaches the theme by a link of
/// its own only, and is given none.A later theme, variant or colour set gives the waiting shapes of masters the page's numbers again and has them follow the style
/// ([`Planner::shape`]); a shape with no master takes a theme from [`apply`] only.
///
/// **Bounded** as [`follow_all`] is: at most [`MAX_FOLLOWED_SHAPES`] shapes named and [`MAX_THEMED_SHAPES`] looked at, and nothing is done on a page with no theme.
fn keep_own_look(doc: &mut Document, page: u32, ids: &[u32]) -> Result<(), Problem> {
    if !selection_of(doc, page).is_some_and(|s| s.is_themed()) || theme_style_id(doc).is_none_or(|s| s == 0) {
        return Ok(());
    }
    if ids.len() > MAX_FOLLOWED_SHAPES {
        return Err(Problem::failed(format!(
            "a command puts at most {MAX_FOLLOWED_SHAPES} shapes on a themed page at a time; this one made {}",
            ids.len()
        )));
    }
    let mut places: Vec<Vec<u32>> = Vec::new();
    {
        let mut masters = Masters::default();
        let mut seen = 0_usize;
        for id in ids {
            let Some(at) = crate::draw::page_index::find_shape(doc, page, *id) else { continue };
            let Some(top) = doc.shape(&at) else { continue };
            let mut work: Vec<(Vec<u32>, &Shape, Option<u32>)> = vec![(at.path.clone(), top, None)];
            while let Some((path, shape, above)) = work.pop() {
                seen = seen.saturating_add(1);
                if seen > MAX_THEMED_SHAPES {
                    return Err(Problem::failed(format!("a command makes at most {MAX_THEMED_SHAPES} shapes on a themed page at a time")));
                }
                if !shape.del
                    && shape.sheet.cell(COLOUR_SCHEME).is_none()
                    && let Some((stands, _)) = masters.stands_for(doc, shape, above)
                    && master_shape(doc, &stands).is_some_and(|theirs| theirs.sheet.cell(COLOUR_SCHEME).is_none() || asks_for_itself(theirs))
                {
                    places.push(path.clone());
                }
                if path.len() < MAX_SHAPE_DEPTH {
                    for (k, child) in shape.children.iter().enumerate() {
                        let mut inside = path.clone();
                        inside.push(u32::try_from(k).unwrap_or(u32::MAX));
                        work.push((inside, child, shape.master.or(above)));
                    }
                }
            }
        }
    }
    for path in &places {
        let shape = shape_mut(doc, page, path).ok_or_else(|| Problem::failed("a shape of the page is not there"))?;
        Arc::make_mut(&mut shape.sheet)
            .set_cell(&CellAddr::direct(COLOUR_SCHEME), Cell::constant(Value::from_text("0")))
            .map_err(|e| Problem::failed(e.to_string()))?;
    }
    // A colour a master gives by a formula of `THEMEVAL` is the formula's default now (`new_colours.rs`).
    for id in ids {
        super::new_colours::settle(doc, page, *id)?;
    }
    Ok(())
}

/// Whether `shape` or a shape inside it reads the `Theme` style, by a link of its own or through the shape of a master it stands for. A command that draws a shape's members again asks it,
/// so that a change of look neither gives the theme to a shape that had none nor takes it from one that had it. At most [`MAX_THEMED_SHAPES`] shapes are looked at.
pub fn reads_theme_style(doc: &Document, shape: &Shape) -> bool {
    let Some(style) = theme_style_id(doc).filter(|s| *s != 0) else { return false };
    let linked = |links: Links| [links.line, links.fill, links.text].contains(&Some(style));
    let mut masters = Masters::default();
    let mut work: Vec<(&Shape, Option<u32>, usize)> = vec![(shape, None, 0)];
    let mut seen = 0_usize;
    while let Some((shape, above, depth)) = work.pop() {
        seen = seen.saturating_add(1);
        if seen > MAX_THEMED_SHAPES {
            break;
        }
        let own_zero = shape.sheet.cell(COLOUR_SCHEME).and_then(|c| c.value.as_ref()).and_then(whole) == Some(0);
        if !shape.del && (linked(shape.sheet.links) || (!own_zero && masters.stands_for(doc, shape, above).is_some_and(|(_, theirs)| linked(theirs))))
        {
            return true;
        }
        if depth < MAX_SHAPE_DEPTH {
            work.extend(shape.children.iter().map(|child| (&**child, shape.master.or(above), depth + 1)));
        }
    }
    false
}

/// The embellishment levels, each at the number the page sheet's `EmbellishmentIndex` holds for it: 0 is the level of the page's style variant.
pub const EMBELLISHMENT_LEVELS: [&str; 4] = ["automatic", "low", "medium", "high"];

const EMBELLISHMENT: &str = "EmbellishmentIndex";

/// The embellishment level page `page` selects, as a word of [`EMBELLISHMENT_LEVELS`]: `automatic` for a page that holds no `EmbellishmentIndex` (or is not there) and `custom` for
/// what a file holds that is none of the four numbers.
pub fn embellishment_of(doc: &Document, page: u32) -> &'static str {
    let Some(cell) = doc.page(page).and_then(|p| p.sheet.cell(EMBELLISHMENT)) else { return "automatic" };
    cell.value.as_ref().and_then(whole).and_then(|n| usize::try_from(n).ok()).and_then(|n| EMBELLISHMENT_LEVELS.get(n).copied()).unwrap_or("custom")
}

/// Gives pages an embellishment level (`theme.embellishment`): writes `level` (0 to 3) into the page sheet's `EmbellishmentIndex`, works the page out again and routes
/// what the page's shapes moved. A page that holds the number already, and for 0 a page that holds no such cell, is left as it is. A shape that holds a level of its own keeps it. A
/// page with no theme is an error. All or nothing, as [`apply`].
pub fn set_embellishment(doc: &mut Document, pages: &[u32], level: u8) -> Result<Applied, Problem> {
    if usize::from(level) >= EMBELLISHMENT_LEVELS.len() {
        return Err(Problem::bad(format!("an embellishment level is 0 to 3, not {level}")));
    }
    for page in pages {
        require_page(doc, *page)?;
        if !selection_of(doc, *page).is_some_and(|s| s.is_themed()) {
            return Err(Problem::failed(format!("page {page} has no theme: apply one first")));
        }
    }
    let before = Since::of(doc);
    let mut applied = Applied { pages: pages.to_vec(), ..Applied::default() };
    for &page in pages {
        let held = doc.page(page).and_then(|p| p.sheet.cell(EMBELLISHMENT)).map(|cell| cell.value.as_ref().and_then(whole));
        let same = match held {
            Some(now) => now == Some(u32::from(level)),
            None => level == 0,
        };
        if same {
            continue;
        }
        let write = CellWrite {
            addr: CellAddr::direct(EMBELLISHMENT),
            edit: CellEdit::Value(Value::from_text(&level.to_string())),
            origin: WriteOrigin::Drawing,
        };
        doc.write_cells(&SheetRef::Page(page), vec![write])?;
        recalculate(doc, &before, page, &Budget::default())?;
        applied.changed_pages.push(page);
    }
    route_changed(doc, &before, &applied.changed_pages, &Budget::default())?;
    Ok(applied)
}

/// Carries out the edits: the links and the scheme cells of each shape. `follows` are the masters' shapes [`through_masters`] has follow the style, which [`super::masters::link`]
/// linked before. Returns how many times a shape began to follow the style (through its master or by a link of its own) and how many cells were rewritten.
fn carry_out(doc: &mut Document, page: u32, plan: &[ShapeEdit], style: Option<u32>, follows: &Families) -> Result<(usize, usize), Problem> {
    let (mut links, mut cells) = (0_usize, 0_usize);
    for edit in plan {
        let shape = shape_mut(doc, page, &edit.path).ok_or_else(|| Problem::failed("a shape of the page is not there"))?;
        if edit.restore {
            let mut counted = shape.counted_sheet();
            for name in REMOVED_CELLS {
                counted.remove_cell(&CellAddr::direct(name));
            }
        }
        let sheet = Arc::make_mut(&mut shape.sheet);
        if let Some(id) = style {
            let mut relinked = false;
            let linked_now = edit.stands.as_ref().and_then(|at| follows.get(at));
            for (f, follow) in edit.families.iter().enumerate() {
                let through = family(edit.theirs, f) == Some(id) || linked_now.is_some_and(|fs| fs.get(f).copied().unwrap_or(false));
                let (wanted, starts) = match follow {
                    Follow::Nothing => continue,
                    Follow::Own => (Some(id), true),
                    // The master's shape follows the style: the shape keeps no link of its own.
                    Follow::Master { starts } if through => (None, *starts),
                    // It cannot: the shape links the style itself, as before, or keeps the link it has.
                    Follow::Master { starts: true } => (Some(id), true),
                    Follow::Master { starts: false } => continue,
                };
                let link = family_mut(&mut sheet.links, f);
                if *link != wanted {
                    *link = wanted;
                    relinked = true;
                }
                if starts {
                    links = links.saturating_add(1);
                }
            }
            if relinked {
                drop_raw_links(sheet);
            }
        }
        for (place, number) in &edit.selectors {
            let Some(name) = SELECTORS.get(*place) else { continue };
            let Some(mut cell) = sheet.cell(name).cloned() else { continue };
            cell.value = Some(Value::from_text(&number.to_string()));
            sheet.set_cell(&CellAddr::direct(name), cell).map_err(|e| Problem::failed(e.to_string()))?;
            cells = cells.saturating_add(1);
        }
    }
    Ok((links, cells))
}

/// Works the whole page out again, which is what a changed theme asks of `calc` (the module documentation).
///
/// [`recalculate`] of a page under the budget of an application, for a command that changes what a page's theme cells read (`custom.rs`).
pub(super) fn recalculate_page(doc: &mut Document, before: &Since, page: u32) -> Result<(), Problem> {
    recalculate(doc, before, page, &Budget::default())
}

/// Applying a theme writes the page's selector cells, the style links of shapes and the theme part, and no size and no cell of a geometry row: the
/// arguments of an elliptical arc's `C` and `D` are what they were, so the pass leaves those pairs as the file holds them (`arcs_untouched`). The pass is
/// measured from `before`, the document as the command found it (`Changes::since`): an instance is given a cell it inherits only where the theme changed
/// what the cell works out to on it, and not one for every cell this evaluator works out otherwise than the file.
pub(super) fn recalculate(doc: &mut Document, before: &Since, page: u32, budget: &Budget) -> Result<(), Problem> {
    let changes = Changes { whole_page: true, arcs_untouched: true, since: before.clone(), ..Changes::default() };
    let report = commit_changed(doc, budget, crate::measure::eval_options(), page, &changes);
    if report.budget_exhausted || report.memory_exhausted {
        return Err(Problem::failed("the page is too large to recalculate"));
    }
    Ok(())
}

/// Works every page out again after a call that wrote cells of the styles and no page's own (`document.sketch`), and routes the connectors of the shapes that moved, as an application of a theme
/// does: measured from `before`, so that only what the call changed is written.
pub(crate) fn recalculate_after_styles(doc: &mut Document, before: &Since) -> Result<(), Problem> {
    let pages: Vec<u32> = doc.pages.iter().map(|page| page.id).collect();
    for &page in &pages {
        recalculate(doc, before, page, &Budget::default())?;
    }
    route_changed(doc, before, &pages, &Budget::default())
}

/// **The connectors glued to the shapes that the theme resized are routed again**, on the `pages` it changed, once each has been worked out: a theme
/// gives the text another face and a compartment wraps in it or a shape that is sized to its text changes, and the connection points a connector is glued to move with the shape; its ends
/// follow them by their formulas and the legs between them stay where they were unless they are routed. `before` is the drawing as the command found it. **The pages share one budget of
/// steps, the steps of `budget`** (a preview has a tenth of an application's): a drawing of many pages that each cost just under it was routed in as many budgets. When it is spent the theme
/// is refused, in the words of a recalculation that passes its budget, with the drawing as it was.
pub(super) fn route_changed(doc: &mut Document, before: &Since, pages: &[u32], budget: &Budget) -> Result<(), Problem> {
    let Some(was) = before.document() else { return Ok(()) };
    let mut steps = budget.steps;
    crate::draw::route_recalculated_on_within(doc, was, pages, &mut steps)
}

/// Writes the page's seven selector cells where they differ from `target`. Returns whether any was written.
pub(super) fn write_page_cells(doc: &mut Document, page: u32, target: [u32; 7], custom: Option<&str>) -> Result<bool, Problem> {
    let now = selection_of(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?.numbers();
    let sheet = doc.page(page).map(|p| Arc::clone(&p.sheet));
    // The formula of a custom set (`custom` is given where the page does not name that set yet) is written even where the number stays.
    let formula_of = |name: &str| custom.filter(|_| name == COLOUR_CELL);
    let writes: Vec<CellWrite> = SELECTORS
        .iter()
        .zip(target)
        .zip(now)
        .filter(|((name, wanted), held)| {
            // A page that holds no such cell and wants 0 is as it should be; a cell that holds the number already is left as it is.
            let present = sheet.as_ref().is_some_and(|s| s.cell(name).is_some());
            wanted != held || (!present && *wanted != 0) || formula_of(name).is_some()
        })
        .map(|((name, wanted), _)| {
            let value = Value::from_text(&wanted.to_string());
            let edit = match formula_of(name) {
                Some(formula) => CellEdit::Cell(Cell::with_formula(formula, Some(value))),
                None => CellEdit::Value(value),
            };
            CellWrite { addr: CellAddr::direct(name), edit, origin: WriteOrigin::Drawing }
        })
        .collect();
    if writes.is_empty() {
        return Ok(false);
    }
    doc.write_cells(&SheetRef::Page(page), writes)?;
    Ok(true)
}

/// What a page selects once the command is done, from what it selects now, and which of a shape's own scheme cells take the page's.
fn target_of(choice: &Choice, now: Selection) -> ([u32; 7], [bool; 7]) {
    match choice {
        Choice::None => ([0; 7], EVERY_SELECTOR),
        Choice::Theme(theme, variant) => {
            let n = theme.scheme();
            let v = u32::from(*variant);
            ([n, n, n, n, n, v, v], EVERY_SELECTOR)
        }
        // A themed page keeps the theme's numbers for everything but the colours, whose variant starts again at the set's own order.
        Choice::Colors(set) if now.is_themed() => {
            let n = set.scheme();
            let mine = Selection { colours: n, variation_colours: 0, ..now };
            (mine.numbers(), COLOUR_SELECTORS)
        }
        Choice::Colors(set) => {
            let n = set.scheme();
            ([n, n, n, n, n, 0, 0], EVERY_SELECTOR)
        }
        Choice::Custom(_) => (Selection { colours: CUSTOM_SCHEME, variation_colours: 0, ..now }.numbers(), COLOUR_SELECTORS),
    }
}

/// Applies a choice to these pages (see the module documentation). All or nothing: the caller edits a copy of the document, so an error leaves
/// the drawing as it was. `base` is what a `Theme` style the drawing lacks is based on ([`Base`]); a style the drawing has is used as it is.
pub fn apply(doc: &mut Document, pages: &[u32], choice: Choice, base: Base) -> Result<Applied, Problem> {
    apply_within(doc, pages, choice, base, &Budget::default())
}

/// [`apply`] with the recalculation held to `budget`: a preview makes its copy of the drawing under a smaller one (`preview.rs`). A page too large to be worked out within it is an
/// error and the document is as it was found, as it is for the default budget.
pub fn apply_within(doc: &mut Document, pages: &[u32], choice: Choice, base: Base, budget: &Budget) -> Result<Applied, Problem> {
    for page in pages {
        require_page(doc, *page)?;
    }
    let before = Since::of(doc);
    let mut applied = Applied { pages: pages.to_vec(), ..Applied::default() };
    // A custom set is taken by pages that have a theme, and its part is a copy of the first one's, if the drawing holds none.
    let custom = match choice {
        Choice::Custom(master) => {
            let set = set_by_master(doc, master).ok_or_else(|| Problem::failed("the drawing holds no such theme colors"))?;
            if let Some(page) = pages.iter().find(|page| !selection_of(doc, **page).is_some_and(|s| s.is_themed())) {
                return Err(Problem::failed(format!("page {page} has no theme: apply one first")));
            }
            let lead = pages.iter().find(|id| doc.page(**id).is_some_and(|p| !p.background)).or_else(|| pages.first());
            let now = lead.and_then(|page| selection_of(doc, *page)).unwrap_or_default();
            applied.part_added = ensure_set_part(doc, &set, now)?;
            Some((set.master, colour_formula(doc, &set)?))
        }
        _ => None,
    };
    // What each page selects before the command: a colour set's part depends on it.
    let selected: Vec<Selection> = pages.iter().map(|&page| selection_of(doc, page).unwrap_or_default()).collect();
    // The part joins the drawing, and the `Theme` style with it, for a theme and for a colour set alike.
    let added = match choice {
        Choice::Theme(theme, _) => Some(ensure_part(doc, theme)?),
        Choice::Colors(set) => Some(selected.iter().try_fold(false, |any, now| ensure_colour_part(doc, set, *now).map(|added| any | added))?),
        Choice::Custom(_) | Choice::None => None,
    };
    let style = match added {
        Some(part_added) => {
            applied.part_added = part_added;
            let (id, made) = ensure_theme_style(doc, base)?;
            applied.style_added = made;
            Some(id)
        }
        // Shapes that follow the style already stay as they are: with every selector at 0 they draw as the root style does.
        None => theme_style_id(doc),
    };
    // What each page is to select, and which of a shape's own numbers the command rewrites: a colour set on a themed page keeps the theme's numbers but the colours',
    // read from what the page selects before the command.
    let targets: Vec<([u32; 7], [bool; 7])> = selected.iter().map(|now| target_of(&choice, *now)).collect();
    let follow = if matches!(choice, Choice::None | Choice::Custom(_)) { None } else { style };
    // The style a shape that waits for the theme takes up. A custom set has no shape begin to follow the style otherwise, and wakes the waiting ones all the same.
    let waking = if matches!(choice, Choice::Custom(_)) { style.filter(|s| *s != 0) } else { follow };
    // On a themed page a colour set changes the colours alone: no shape begins to follow the style there, whose line weights and the rest are the theme's, but one that
    // waits for the theme.
    let follows_on: Vec<Option<u32>> =
        selected.iter().map(|now| if matches!(choice, Choice::Colors(_)) && now.is_themed() { None } else { follow }).collect();
    // The pages' cells first, then the plans: which master's shape can follow the style is decided for all the pages at once, from what every page selects after the command
    // And the masters are linked before any shape is carried out and any page is worked out again.
    let mut wrote = Vec::with_capacity(pages.len());
    for (&page, (target, _)) in pages.iter().zip(&targets) {
        // A page that names the set already, in whatever form, keeps its formula.
        let formula =
            custom.as_ref().filter(|(master, _)| set_of_page(doc, page).map(|s| s.master) != Some(*master)).map(|(_, formula)| formula.as_str());
        wrote.push(write_page_cells(doc, page, *target, formula)?);
    }
    let mut plans = Vec::with_capacity(pages.len());
    for ((&page, (target, rewrite)), &on) in pages.iter().zip(targets).zip(&follows_on) {
        let wake = if on.is_none() { waking } else { None };
        plans.push(plan_page(doc, page, target, on, rewrite, wake)?);
    }
    // The pages whose shapes are all planned to follow: the others' shapes are looked at where a master's shape is linked.
    let covered: Vec<u32> = pages.iter().zip(&follows_on).filter(|(_, on)| on.is_some()).map(|(&page, _)| page).collect();
    let follows = match waking {
        Some(theme) => through_masters(doc, &plans, &covered, theme),
        None => Families::new(),
    };
    if let Some(theme) = waking {
        super::masters::link(doc, &follows, theme)?;
    }
    for ((plan, wrote), &on) in plans.iter().zip(wrote).zip(&follows_on) {
        // `waking` for a page with no `on` of its own links the waiting shapes alone: no other edit of such a page asks for a link.
        let (links, cells) = carry_out(doc, plan.page, &plan.plan, on.or(waking), &follows)?;
        applied.links_made = applied.links_made.saturating_add(links);
        applied.cells_rewritten = applied.cells_rewritten.saturating_add(cells);
        applied.locked = applied.locked.saturating_add(plan.locked);
        applied.theme_locked = applied.theme_locked.saturating_add(plan.theme_locked);
        if (wrote || !plan.plan.is_empty()) && !applied.changed_pages.contains(&plan.page) {
            applied.changed_pages.push(plan.page);
        }
    }
    for &page in &applied.changed_pages {
        recalculate(doc, &before, page, budget)?;
    }
    route_changed(doc, &before, &applied.changed_pages, budget)?;
    Ok(applied)
}

/// Picks a variant of the theme the pages select: `colours` and `styles` are places 0 to 3 in the lists of variants. A page that selects no theme
/// is an error. All or nothing, as [`apply`].
pub fn set_variants(doc: &mut Document, pages: &[u32], colours: Option<u8>, styles: Option<u8>) -> Result<Applied, Problem> {
    set_variants_within(doc, pages, colours, styles, &Budget::default())
}

/// [`set_variants`] with the recalculation held to `budget` (see [`apply_within`]).
pub fn set_variants_within(doc: &mut Document, pages: &[u32], colours: Option<u8>, styles: Option<u8>, budget: &Budget) -> Result<Applied, Problem> {
    for page in pages {
        require_page(doc, *page)?;
        if !selection_of(doc, *page).is_some_and(|s| s.is_themed()) {
            return Err(Problem::failed(format!("page {page} has no theme to give a variant")));
        }
    }
    let before = Since::of(doc);
    let mut applied = Applied { pages: pages.to_vec(), ..Applied::default() };
    for &page in pages {
        let now = selection_of(doc, page).unwrap_or_default();
        let mut target = now.numbers();
        if let Some(c) = colours {
            target[5] = u32::from(c);
        }
        if let Some(s) = styles {
            target[6] = u32::from(s);
        }
        let wrote = write_page_cells(doc, page, target, None)?;
        // A variant has no shape begin to follow the style but one that waits for the theme.
        let wake = theme_style_id(doc).filter(|s| *s != 0);
        let plan = plan_page(doc, page, target, None, EVERY_SELECTOR, wake)?;
        let follows = match wake {
            Some(theme) => through_masters(doc, std::slice::from_ref(&plan), &[], theme),
            None => Families::new(),
        };
        if let Some(theme) = wake {
            super::masters::link(doc, &follows, theme)?;
        }
        let PagePlan { plan, locked, theme_locked, .. } = plan;
        let (links, cells) = carry_out(doc, page, &plan, wake, &follows)?;
        applied.links_made = applied.links_made.saturating_add(links);
        applied.cells_rewritten = applied.cells_rewritten.saturating_add(cells);
        applied.locked = applied.locked.saturating_add(locked);
        applied.theme_locked = applied.theme_locked.saturating_add(theme_locked);
        if wrote || !plan.is_empty() {
            recalculate(doc, &before, page, budget)?;
            applied.changed_pages.push(page);
        }
    }
    route_changed(doc, &before, &applied.changed_pages, budget)?;
    Ok(applied)
}

/// Gives pages the effect lists or the connector lists of a scheme (`theme.effects`, `theme.connectors`). On each page it writes the one selector of `kind`,
/// gives the shapes' own numbers of that selector the new one, keeps the page's theme in a part that carries the lists it now selects
/// (`composite.rs`) and works the page out again. A page that selects the scheme already is left as it is. A page with no theme is an error. All or nothing, as [`apply`].
pub fn set_scheme(doc: &mut Document, pages: &[u32], kind: ListKind, scheme: &OfferedScheme) -> Result<Applied, Problem> {
    set_scheme_within(doc, pages, kind, scheme, &Budget::default())
}

/// [`set_scheme`] with the recalculation held to `budget` (see [`apply_within`]).
pub fn set_scheme_within(doc: &mut Document, pages: &[u32], kind: ListKind, scheme: &OfferedScheme, budget: &Budget) -> Result<Applied, Problem> {
    for page in pages {
        require_page(doc, *page)?;
        if !selection_of(doc, *page).is_some_and(|s| s.is_themed()) {
            return Err(Problem::failed(format!("page {page} has no theme: apply one first")));
        }
    }
    let before = Since::of(doc);
    let mut applied = Applied { pages: pages.to_vec(), ..Applied::default() };
    for &page in pages {
        let now = selection_of(doc, page).unwrap_or_default();
        // The place of the one selector in [`SELECTORS`].
        let (target, place) = match kind {
            ListKind::Effects => (Selection { effects: scheme.number, ..now }, 2),
            ListKind::Connectors => (Selection { connectors: scheme.number, ..now }, 3),
        };
        if target == now {
            continue;
        }
        applied.part_added |= ensure_composite(doc, now, target, Some((kind, scheme)))?;
        write_page_cells(doc, page, target.numbers(), None)?;
        let rewrite: [bool; 7] = std::array::from_fn(|i| i == place);
        let PagePlan { plan, locked, theme_locked, .. } = plan_page(doc, page, target.numbers(), None, rewrite, None)?;
        let (_, cells) = carry_out(doc, page, &plan, None, &Families::new())?;
        applied.cells_rewritten = applied.cells_rewritten.saturating_add(cells);
        applied.locked = applied.locked.saturating_add(locked);
        applied.theme_locked = applied.theme_locked.saturating_add(theme_locked);
        recalculate(doc, &before, page, budget)?;
        applied.changed_pages.push(page);
    }
    route_changed(doc, &before, &applied.changed_pages, budget)?;
    Ok(applied)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use std::cell::Cell;

    use diacraft_doc::{Cell as DocCell, CellName, Page};

    use super::*;

    thread_local! {
        /// The resolvers `Planner::shape` made: counted, so that a test holds the locks' lookup to one resolver for the page.
        pub(super) static RESOLVERS_MADE: Cell<usize> = const { Cell::new(0) };
    }

    /// A shape that holds a scheme cell of its own, a number the page does not select, and a lock.
    fn shape_with_own_cells(id: u32) -> Shape {
        let mut shape = Shape::new(id);
        shape.kind = ShapeType::Shape;
        let mut sheet = diacraft_doc::Sheet::default();
        for (name, value) in [("ColorSchemeIndex", "40"), ("LockThemeFonts", "0")] {
            sheet.cells.insert(CellName::new(name), DocCell::constant(Value::from_text(value)));
        }
        shape.sheet = Arc::new(sheet);
        shape
    }

    #[test]
    fn the_locks_of_a_page_are_found_through_one_resolver_whatever_the_shapes() {
        let mut doc = Document::empty();
        let mut page = Page::new(1, "P");
        page.shapes = ShapeList::from_vec((1..=2_000).map(|id| Arc::new(shape_with_own_cells(id))).collect());
        doc.pages.push(Arc::new(page));
        RESOLVERS_MADE.with(|c| c.set(0));
        let plan = plan_page(&doc, 1, [1001, 1001, 1001, 1001, 1001, 0, 0], None, EVERY_SELECTOR, None).unwrap().plan;
        assert_eq!(plan.len(), 2_000, "every shape has a number of its own to change");
        assert_eq!(RESOLVERS_MADE.with(Cell::get), 1, "one resolver for the page, and not one for each shape");
    }

    #[test]
    fn a_page_with_no_shape_that_has_a_number_of_its_own_makes_no_resolver() {
        let mut doc = Document::empty();
        let mut page = Page::new(1, "P");
        page.shapes = ShapeList::from_vec((1..=100).map(|id| Arc::new(Shape::new(id))).collect());
        doc.pages.push(Arc::new(page));
        RESOLVERS_MADE.with(|c| c.set(0));
        plan_page(&doc, 1, [0; 7], Some(1), EVERY_SELECTOR, None).unwrap();
        assert_eq!(RESOLVERS_MADE.with(Cell::get), 0);
    }
}
