//! The stencils the Shapes window lists, read from the engine's `stencil.list`, and what each master's tile shows.
//!
//! **The window knows no stencil by name.** It asks the engine which stencils there are and which masters each holds (`{stencils: [{id,
//! name, builtin, masters: [{id, name, width, height, hidden, icon, ..}]}]}`), shows a row for each stencil and the masters of the one chosen,
//! and drops a master by its id with `shape.drop` (with `stencil` for a stencil opened from a file). A stencil the engine gains appears with
//! no change here. **A hidden master is left out** (`hidden: true`: a window may), and at most
//! [`MAX_MASTERS`] of a stencil are shown (the engine lists 2,048).
//!
//! **A tile's figure.** The masters of Basic Shapes have figures drawn in code (`icons`), found by their names. **A master of a stencil
//! file that has an icon is drawn from it** (`icon_image.rs`: ICO, PNG and BMP; the engine hands the bytes over, `OpenedStencil::icon_bytes`).
//! Every other master is drawn from its own outline: the window drops it on a scratch drawing, reads the outline back the way the pointer does
//! (`edit/scene.rs`: lines, ellipses and the arcs of ellipses, walked), and draws that as an unfilled outline fitted to the tile; for a master of a
//! stencil file the scratch drawing is a session of its own that has the file open (`Scratch`), so the person's drawing is not touched. A
//! master the engine cannot drop (a stencil this window was told of and the engine was not) is drawn as a plain box of its default size.
//!
//! **Lines, and no fills.** A tile draws the outline of what the page paints. A path that the page gives no line and fills with the paper's own white is left out unless a colour lies
//! under it (`seen_on_paper`): on the page it shows nothing, and its outline would be a box the shape does not have.
//!
//! **One-dimensional and group masters**. A master of the engine's own that is one-dimensional (a connector, or a figure drawn along a line) is drawn as its line
//! with the marks and the pattern the list gives it (`ends: {begin, end, pattern}`: `tile_ends.rs`), in a box that holds the line and its geometry together. A group master is drawn
//! as the outlines of its members at every depth, and not as the group's own box, which holds nothing.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_engine::stencil::Units;
use diacraft_engine::stencil::quick::MAX_KEY_BYTES;
use serde_json::{Value, json};

use crate::edit::geom::{self, P};
use crate::edit::scene::{Ink, Item, Kind as ItemKind, Scene};
use crate::icons::Base;
use crate::tile_ends::{self, Ends};

/// The most stencils (open or available), masters of one stencil, and characters of a name the window takes from a list. The built-in catalogue planned for 0.2.6 holds about 250
/// stencils, and More Shapes lists every one of them.
const MAX_STENCILS: usize = 1_024;
pub const MAX_MASTERS: usize = 2_048;
const NAME_CHARS: usize = 64;
/// The most characters of a master's prompt the window keeps.
const PROMPT_CHARS: usize = 512;
/// The most members of a group master, and the most points in all, that a tile is drawn from: a hostile group is drawn to these and no further.
const MAX_TILE_MEMBERS: usize = 256;
const MAX_TILE_POINTS: usize = 20_000;
/// The most corners and vertices the cutting of one figure's areas into triangles looks at ([`geom::triangulate_within`]): the longest ring of the bundled crops takes some 4 million,
/// and a hostile ring stops here, with the rest of its fill cut as a fan.
const FILL_WORK: usize = 100_000_000;

/// One master of a stencil.
#[derive(Clone, Debug, PartialEq)]
pub struct MasterInfo {
    /// What `shape.drop` takes as `master`.
    pub id: String,
    pub name: String,
    /// The default size in inches.
    pub width: f64,
    pub height: f64,
    /// A one-dimensional connector; zero height is intentional.
    pub one_d: bool,
    /// Whether the AutoConnect strip may offer it: `stencil.list`'s `autoconnect`, false for a part of a structure and a master of a stencil that does not feed the strip
    /// True when the list says nothing.
    pub autoconnect: bool,
    /// Whether its drop is put in a structure (`stencil.list`'s `part`: a Swimlane, a Separator, a stencil file's master typed `Container` or `List`): let go on an AutoConnect
    /// arrow, it is dropped as any drop of it is, and joined to nothing.
    pub part: bool,
    /// Whether its drop runs a report and places no shape of its own (`stencil.list`'s `report`): its tile is its own figure, and the report is never run for it.
    pub report: bool,
    /// The id of the stencil file it is in, which `shape.drop` takes as `stencil`; `None` for a built-in stencil.
    pub stencil: Option<String>,
    /// The built-in stencil a drop of it names as `stencil`, where its membership there differs (`stencil.list`'s `member_of`); `None` for any other master.
    pub member_of: Option<String>,
    /// Whether the engine says it has an icon (`stencil.list`'s `icon` is not null).
    pub icon: bool,
    /// The stencil the master is in, for a master listed in a stencil that gathers the masters of several (the Quick Shapes stencil and the search results): the heading it stands
    /// under and the stencil an Add to Quick Shapes names. `None` for a master listed in its own stencil.
    pub home: Option<Home>,
    /// The line ends and the pattern of a one-dimensional master of the engine's own (`stencil.list`'s `ends`), which its tile draws; `None` where the list says none.
    pub ends: Option<Ends>,
    /// What the master says of itself (`Prompt`, or a list's `prompt`): the tile's accessible description.
    pub prompt: Option<String>,
    /// What the master is as a pattern (`stencil.list`'s `pattern`): its patterns join the end of the Format Shape pane's pattern list or dash list while its stencil is
    /// open. `None` for a master that is no pattern.
    pub pattern: Option<PatternUse>,
}

/// What a pattern master patterns: a fill or a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatternUse {
    Fill,
    Line,
}

impl PatternUse {
    /// The word of `stencil.list`'s `pattern`: `fill` or `line`.
    fn read(v: &Value) -> Option<PatternUse> {
        match v.as_str()? {
            "fill" => Some(PatternUse::Fill),
            "line" => Some(PatternUse::Line),
            _ => None,
        }
    }
}

/// The stencil a master of a gathered list is in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Home {
    pub id: String,
    pub name: String,
}

impl MasterInfo {
    /// Whether the tile draws the master's line ends and pattern (`tile_ends.rs`): a master of the engine's own that is one-dimensional, a connector or a figure drawn
    /// along a line. A one-dimensional master of a stencil file keeps its own outline, whatever direction it has, and its list gives it no ends.
    pub fn directed_preview(&self) -> bool {
        self.stencil.is_none() && self.one_d
    }

    /// What the figures and icons of masters are kept by, and what tells a tile apart: the master's id, for a stencil file the stencil's as well, and for a built-in master listed with a
    /// membership of its own (`member_of`) that stencil's: a search lists a master that two stencils share once for each, and the two tiles are two.
    pub fn key(&self) -> String {
        match (&self.stencil, &self.member_of) {
            (Some(stencil), _) => format!("{stencil}\u{1}{}", self.id),
            (None, Some(member_of)) => format!("{member_of}\u{2}{}", self.id),
            (None, None) => self.id.clone(),
        }
    }
}

/// One stencil.
#[derive(Clone, Debug, PartialEq)]
pub struct StencilInfo {
    pub id: String,
    pub name: String,
    /// A stencil of the engine's own, which stays; `false` for one opened from a file, which can be closed.
    pub builtin: bool,
    /// What the More Shapes menu files it under (`stencil.list`'s `category`); `None` for a stencil file, and for a list that names none.
    pub category: Option<String>,
    /// The folders it stands in, from the category down (`stencil.list`'s `category_path`; [`tree::path_of`]); none for a stencil file and a gathering.
    pub folders: Vec<tree::FolderRef>,
    /// The other folders it stands in too, each from its category down (`stencil.list`'s `also_paths`; [`tree::also_of`]).
    pub also: Vec<Vec<tree::FolderRef>>,
    pub masters: Vec<MasterInfo>,
    /// The stencil's pattern masters that are no shape to drop (`stencil.list`'s `patterns`): the fill and line pattern lists offer them while the stencil is open,
    /// and the Shapes window shows none of them.
    pub patterns: Vec<MasterInfo>,
    /// What the stencil is: one of the engine's (or a file's), or one the window makes of the masters of several.
    pub kind: Kind,
    /// How many of `masters`, from the first, are the stencil's Quick Shapes (above its divider): `stencil.quick`'s group, which the window puts first.
    pub quick: usize,
    /// Whether the drawing set the stencil's Quick Shapes (an empty group is then shown with its hint, and Reset Stencil has something to undo).
    pub customized: bool,
}

/// What a stencil of the Shapes window is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    /// A stencil of the engine's or one opened from a file.
    #[default]
    Normal,
    /// The Quick Shapes stencil: the Quick Shapes of every open stencil, each stencil's under its name.
    Quick,
    /// The results of a search for shapes, each stencil's matches under its name.
    Search,
}

/// The id of the Quick Shapes stencil, and of the search results, in the window's list.
pub const QUICK_ID: &str = "quick";
pub const SEARCH_ID: &str = "search";

impl StencilInfo {
    /// Whether the stencil is a window's own gathering (its masters are not its own).
    pub fn is_gathered(&self) -> bool {
        self.kind != Kind::Normal
    }

    /// The masters the AutoConnect strip offers from this stencil (`stencil.quick`'s `offer`): at most [`OFFERED`] of the Quick Shapes it may offer
    /// (no connector, no part of a structure, nothing of a stencil that does not feed it), and **the stencil's first ones it may when it has none**. A gathering offers the first it may.
    /// None for a stencil that feeds the strip nothing: the flyout then takes the next stencil's (`DiacraftApp::autoconnect_offer`).
    pub fn offer(&self) -> Vec<&MasterInfo> {
        let fed = |m: &&MasterInfo| !m.one_d && m.autoconnect;
        let first: Vec<&MasterInfo> = self.masters.iter().take(self.quick).filter(fed).take(OFFERED).collect();
        if first.is_empty() { self.masters.iter().filter(fed).take(OFFERED).collect() } else { first }
    }
}

/// The most masters the AutoConnect strip shows.
pub const OFFERED: usize = 4;

/// A built-in stencil that is not open: `stencil.list`'s `available`, which More Shapes opens (`stencil.open {id}`).
#[derive(Clone, Debug, PartialEq)]
pub struct AvailableStencil {
    pub id: String,
    pub name: String,
    pub category: Option<String>,
    /// The folders it stands in, from the category down ([`tree::path_of`]).
    pub folders: Vec<tree::FolderRef>,
    /// The other folders it stands in too ([`tree::also_of`]).
    pub also: Vec<Vec<tree::FolderRef>>,
    /// How many masters it holds.
    pub masters: usize,
}

fn text(v: &Value, key: &str) -> Option<String> {
    let s = v.get(key)?.as_str()?;
    let s: String = s.chars().filter(|c| !c.is_control()).take(NAME_CHARS).collect();
    (!s.trim().is_empty()).then_some(s)
}

/// A master's id as the engine finds it again: at most [`MAX_KEY_BYTES`] bytes with no control character, and never cut (a cut id is another master's or none's).
fn key_of(v: &Value, key: &str) -> Option<String> {
    let s = v.get(key)?.as_str()?;
    (s.len() <= MAX_KEY_BYTES && !s.chars().any(char::is_control) && !s.trim().is_empty()).then(|| s.to_owned())
}

/// A master's prompt as the window can say it: one line, with control characters as spaces, at most 512 characters; `None` for a blank one.
pub fn prompt_of(text: &str) -> Option<String> {
    let line: String = text.chars().take(PROMPT_CHARS).map(|c| if c.is_control() { ' ' } else { c }).collect();
    let line = line.trim();
    (!line.is_empty()).then(|| line.to_owned())
}

fn size(v: &Value, key: &str) -> f64 {
    v.get(key).and_then(Value::as_f64).filter(|n| n.is_finite() && *n > 0.0 && *n < 1.0e4).unwrap_or(1.0)
}

/// One master of an answer of `stencil.list`, `stencil.quick` or `stencil.search`; `file` is the id of the stencil file it is in (a built-in master drops by its id alone), and `home`
/// the stencil a gathered list says it is in. `None` for a master with no id or name, or a hidden one.
fn master_of(m: &Value, file: Option<&str>, home: Option<&Home>) -> Option<MasterInfo> {
    if m.get("hidden").and_then(Value::as_bool) == Some(true) {
        return None;
    }
    let one_d = m.get("one_d").and_then(Value::as_bool).unwrap_or(false);
    Some(MasterInfo {
        id: key_of(m, "id")?,
        name: text(m, "name")?,
        width: size(m, "width"),
        height: if one_d && m.get("height").and_then(Value::as_f64) == Some(0.0) { 0.0 } else { size(m, "height") },
        one_d,
        autoconnect: m.get("autoconnect").and_then(Value::as_bool) != Some(false),
        part: m.get("part").and_then(Value::as_bool) == Some(true),
        // A master that stands for a group a rule builds is drawn from its own figure and never built for its tile, as a report master is.
        report: file.is_none() && ["report", "built"].iter().any(|key| m.get(*key).is_some_and(Value::is_string)),
        stencil: file.map(str::to_owned),
        member_of: if file.is_none() { key_of(m, "member_of") } else { None },
        icon: m.get("icon").is_some_and(Value::is_object),
        home: home.cloned(),
        ends: m.get("ends").and_then(Ends::read),
        prompt: m.get("prompt").and_then(Value::as_str).and_then(prompt_of),
        pattern: m.get("pattern").and_then(PatternUse::read),
    })
}

/// The masters of an array of them, at most [`MAX_MASTERS`].
fn masters_of(list: Option<&Value>, file: Option<&str>, home: Option<&Home>) -> Vec<MasterInfo> {
    masters_of_at_most(list, file, home, MAX_MASTERS)
}

/// [`masters_of`] with a cap of its own: what is left of the cap of a gathering, so that many groups are read to that cap in all and not to each.
fn masters_of_at_most(list: Option<&Value>, file: Option<&str>, home: Option<&Home>, most: usize) -> Vec<MasterInfo> {
    list.and_then(Value::as_array).map(|ms| ms.iter().filter_map(|m| master_of(m, file, home)).take(most).collect()).unwrap_or_default()
}

/// Gives the masters of the engine's own that have a US and a metric size the size of `units`: for a list the window keeps (the results of a search) while the page on view changes.
pub(crate) fn size_for(masters: &mut [MasterInfo], units: Units) {
    for master in masters.iter_mut().filter(|m| m.stencil.is_none()) {
        if let Some(spec) = diacraft_engine::stencil::find_master(&master.id).filter(|m| m.has_unit_sizes()) {
            (master.width, master.height) = spec.size_in(units);
        }
    }
}

/// The stencils in an answer of `stencil.list`. A stencil or master with no id or name is left out; counts are capped.
pub fn parse(list: &Value) -> Vec<StencilInfo> {
    let Some(stencils) = list.get("stencils").and_then(Value::as_array) else { return Vec::new() };
    stencils
        .iter()
        .take(MAX_STENCILS)
        .filter_map(|s| {
            let id = text(s, "id")?;
            let builtin = s.get("builtin").and_then(Value::as_bool).unwrap_or(true);
            // A bundled stencil is listed as built in, and its masters are those of a file: dropped by the stencil's id.
            let bundled = s.get("bundled").and_then(Value::as_bool) == Some(true);
            let masters = masters_of(s.get("masters"), (!builtin || bundled).then_some(id.as_str()), None);
            let patterns = if builtin { masters_of(s.get("patterns"), None, None) } else { Vec::new() };
            Some(StencilInfo {
                name: text(s, "name")?,
                builtin,
                category: text(s, "category"),
                folders: tree::path_of(s),
                also: tree::also_of(s),
                masters,
                patterns,
                id,
                kind: Kind::Normal,
                quick: 0,
                customized: false,
            })
        })
        .collect()
}

/// What an answer of `stencil.quick` says of the Quick Shapes of each stencil: for each of the stencils `list` holds, the master ids of its group in order, and whether the
/// drawing set it; and the Quick Shapes stencil made of them all. Nothing in the answer is trusted: a group for a stencil the list lacks is left out.
pub fn apply_quick(list: &mut [StencilInfo], answer: &Value) -> Option<StencilInfo> {
    let groups = answer.get("stencils").and_then(Value::as_array)?;
    let mut gathered: Vec<MasterInfo> = Vec::new();
    for group in groups.iter().take(MAX_STENCILS) {
        let (Some(id), Some(name)) = (text(group, "stencil"), text(group, "name")) else { continue };
        let builtin = group.get("builtin").and_then(Value::as_bool).unwrap_or(true);
        let home = Home { id: id.clone(), name };
        let masters =
            masters_of_at_most(group.get("masters"), (!builtin).then_some(id.as_str()), Some(&home), MAX_MASTERS.saturating_sub(gathered.len()));
        if let Some(stencil) = list.iter_mut().find(|s| s.id == id && !s.is_gathered()) {
            stencil.customized = group.get("customized").and_then(Value::as_bool).unwrap_or(false);
            stencil.quick = put_first(&mut stencil.masters, masters.iter().map(|m| m.id.as_str()));
        }
        gathered.extend(masters);
    }
    Some(StencilInfo {
        id: QUICK_ID.to_owned(),
        name: "Quick Shapes".to_owned(),
        builtin: true,
        category: None,
        folders: Vec::new(),
        also: Vec::new(),
        masters: gathered,
        patterns: Vec::new(),
        kind: Kind::Quick,
        quick: 0,
        customized: false,
    })
}

/// Puts the masters called `ids` (those that are in `masters`) first, in the order of `ids`: → how many were. One pass for the places, and one more to put them: no
/// lookup by scanning.
fn put_first<'a>(masters: &mut Vec<MasterInfo>, ids: impl Iterator<Item = &'a str>) -> usize {
    let places: HashMap<&str, usize> = masters.iter().enumerate().map(|(at, m)| (m.id.as_str(), at)).collect();
    let mut order: Vec<usize> = Vec::new();
    let mut seen: std::collections::HashSet<usize> = std::collections::HashSet::new();
    for id in ids.take(MAX_MASTERS) {
        if let Some(at) = places.get(id).copied()
            && seen.insert(at)
        {
            order.push(at);
        }
    }
    let moved = order.len();
    let mut taken: Vec<Option<MasterInfo>> = std::mem::take(masters).into_iter().map(Some).collect();
    let mut out: Vec<MasterInfo> = Vec::with_capacity(taken.len());
    out.extend(order.iter().filter_map(|at| taken.get_mut(*at).and_then(Option::take)));
    out.extend(taken.into_iter().flatten());
    *masters = out;
    moved
}

/// What an answer of `stencil.search` says: the results as a stencil of their own, and what the search did.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    /// The text that was searched for.
    pub text: String,
    /// The results, each stencil's matches together under its name, in the engine's order.
    pub stencil: StencilInfo,
    /// How many masters matched, listed or not.
    pub matches: u64,
    /// Whether the search reached the end of the stencils (it stops at its limits).
    pub complete: bool,
    /// What the engine says of the search in words (a stop, more matches than were listed).
    pub notes: Vec<String>,
    /// How many times More results was pressed under each heading of the results, by the stencil's id. A new search starts with none.
    pub more: Presses,
}

/// How many times More results was pressed under each heading of the search results, by the stencil's id.
pub type Presses = HashMap<String, u8>;

/// The results in an answer of `stencil.search`. The masters are capped as a listing's are.
pub fn parse_search(answer: &Value) -> Option<Found> {
    let groups = answer.get("results").and_then(Value::as_array)?;
    let mut masters: Vec<MasterInfo> = Vec::new();
    for group in groups.iter().take(MAX_STENCILS) {
        let (Some(id), Some(name)) = (text(group, "id"), text(group, "name")) else { continue };
        let builtin = group.get("builtin").and_then(Value::as_bool).unwrap_or(true);
        let home = Home { id: id.clone(), name };
        masters.extend(masters_of_at_most(
            group.get("masters"),
            (!builtin).then_some(id.as_str()),
            Some(&home),
            MAX_MASTERS.saturating_sub(masters.len()),
        ));
    }
    let notes = answer
        .get("notes")
        .and_then(Value::as_array)
        .map(|n| n.iter().filter_map(Value::as_str).take(4).map(|t| t.chars().filter(|c| !c.is_control()).take(400).collect()).collect())
        .unwrap_or_default();
    let stencil = StencilInfo {
        id: SEARCH_ID.to_owned(),
        name: "Search Results".to_owned(),
        builtin: true,
        category: None,
        folders: Vec::new(),
        also: Vec::new(),
        masters,
        patterns: Vec::new(),
        kind: Kind::Search,
        quick: 0,
        customized: false,
    };
    Some(Found {
        text: answer.get("text").and_then(Value::as_str).map(|t| t.chars().filter(|c| !c.is_control()).take(256).collect()).unwrap_or_default(),
        stencil,
        matches: answer.get("matches").and_then(Value::as_u64).unwrap_or(0),
        complete: answer.get("complete").and_then(Value::as_bool).unwrap_or(true),
        notes,
        more: Presses::new(),
    })
}

/// The built-in stencils in an answer of `stencil.list` that are not open (`available`), with the same bounds as [`parse`].
pub fn parse_available(list: &Value) -> Vec<AvailableStencil> {
    let Some(available) = list.get("available").and_then(Value::as_array) else { return Vec::new() };
    available
        .iter()
        .take(MAX_STENCILS)
        .filter_map(|s| {
            let masters = s.get("masters_total").and_then(Value::as_u64).and_then(|n| usize::try_from(n).ok()).unwrap_or(0);
            Some(AvailableStencil {
                id: text(s, "id")?,
                name: text(s, "name")?,
                category: text(s, "category"),
                folders: tree::path_of(s),
                also: tree::also_of(s),
                masters,
            })
        })
        .collect()
}

/// The stencils the engine has: its `stencil.list`, asked of a session of its own (the command needs no drawing).
pub fn builtin() -> Vec<StencilInfo> {
    Session::new().execute("stencil.list", &json!({})).map(|answer| parse(&answer)).unwrap_or_default()
}

/// A session that is only for drawing the tiles of one stencil: it has the stencil open and a drawing of its own that each master is dropped on. **A stencil is taken as the window's session
/// holds it** (a stencil file; a bundled one), and a file is read once, when it is opened. The person's drawing is never used for this.
pub struct Scratch {
    session: Session,
    /// What the scratch session calls the stencil.
    stencil: String,
}

impl Scratch {
    /// A session with the stencil file `id` open, as `from`, the window's session, has it open: **its model is taken and the file is not read again** (it was read and
    /// parsed when it was opened, under the roots of the request that opened it, and nothing of the path is looked at now), or `None` when `from` has no stencil file of that id (it was
    /// closed) or no more fit.
    pub fn open_file(id: &str, from: &Session) -> Option<Scratch> {
        let mut session = Session::new();
        session.adopt_file(from, id).then(|| Scratch { session, stencil: id.to_owned() })
    }

    /// A session with the bundled stencil `id` open (it has no file, and is named by its id), or `None` when `id` is none of them or it cannot be opened. **Where `from`, the
    /// window's session, has it open, its model is taken and nothing is read again** (a second read of the crop stencil, then one file of 253 masters, took some 52 MiB); else the bytes the program holds are read,
    /// as `stencil.open` reads them.
    pub fn open_bundled(id: &str, from: &Session) -> Option<Scratch> {
        let row = diacraft_engine::stencil::bundled_rows::find(id)?;
        let mut session = Session::new();
        // The drawing comes first: a new one closes a bundled stencil, as it closes a built-in one.
        session.execute("file.new", &json!({})).ok()?;
        if !session.adopt_bundled(from, row.id) {
            session.execute("stencil.open", &json!({"id": row.id})).ok()?;
        }
        Some(Scratch { session, stencil: row.id.to_owned() })
    }

    /// The figure of `master` of the stencil.
    pub fn figure(&mut self, master: &MasterInfo) -> Option<Figure> {
        figure_in(&mut self.session, Some(&self.stencil), master)
    }
}

/// The tiles a stencil shows beyond its masters, drawn quiet: figures the window has and the stencil has no master for yet.
pub fn planned(stencil_id: &str) -> &'static [(Base, &'static str)] {
    match stencil_id {
        "basic" => &[(Base::Star, "Star"), (Base::Cross, "Cross"), (Base::Arrow, "Arrow"), (Base::Cylinder, "Cylinder")],
        _ => &[],
    }
}

/// The figures drawn in code for the masters of Basic Shapes, by name.
pub fn drawn_in_code(name: &str) -> Option<Base> {
    Some(match name {
        "Rectangle" => Base::Rect,
        "Square" => Base::Square,
        "Ellipse" => Base::Ellipse,
        "Circle" => Base::Circle,
        "Triangle" => Base::Triangle,
        "Right Triangle" => Base::RightTriangle,
        "Diamond" => Base::Diamond,
        "Pentagon" => Base::Pentagon,
        "Hexagon" => Base::Hexagon,
        "Octagon" => Base::Octagon,
        "Parallelogram" => Base::Parallelogram,
        "Trapezoid" => Base::Trapezoid,
        _ => return None,
    })
}

/// A master's outline for its tile: points in a box `aspect.0` by `aspect.1` with the longer side 1 (y up), the closed paths with the
/// triangles that fill them, and the open ones.
#[derive(Debug, PartialEq)]
pub struct Figure {
    pub aspect: (f64, f64),
    pub areas: Vec<(Vec<P>, Vec<[usize; 3]>)>,
    pub lines: Vec<Vec<P>>,
    /// Avoid acute miter spikes in the tiny Four-Way Arrow preview. The contour is unchanged.
    pub separate_strokes: bool,
    /// The line pattern `lines` are drawn with (`tile_ends::dashes`): 1 solid, 2 to 23 the table's.
    pub pattern: u8,
    /// The solid marks of a one-dimensional master's line ends: closed polygons, filled with ink, with the triangles that fill them.
    pub fills: Vec<(Vec<P>, Vec<[usize; 3]>)>,
    /// Its hollow and open marks, as polylines, always drawn whole (a hollow one repeats its first point at its end).
    pub marks: Vec<Vec<P>>,
}

impl Figure {
    /// About how many bytes its points and triangles take: what the window's cache of figures charges for it (`cache`).
    pub fn held_bytes(&self) -> usize {
        let filled = |parts: &[(Vec<P>, Vec<[usize; 3]>)]| {
            parts.iter().map(|(p, t)| p.len() * size_of::<P>() + t.len() * size_of::<[usize; 3]>()).fold(0_usize, usize::saturating_add)
        };
        let stroked = |parts: &[Vec<P>]| parts.iter().map(|p| p.len() * size_of::<P>()).fold(0_usize, usize::saturating_add);
        [filled(&self.areas), stroked(&self.lines), filled(&self.fills), stroked(&self.marks)]
            .into_iter()
            .fold(size_of::<Figure>(), usize::saturating_add)
    }
}

/// What a tile shows.
#[derive(Clone, Debug)]
pub enum Art {
    /// A figure drawn in code.
    Icon(Base),
    /// The master's own outline.
    Outline(Arc<Figure>),
    /// A box of the master's default size, for a master whose outline could not be read.
    Box(f64, f64),
    /// The master's icon, a texture of this size in pixels.
    Image(egui::TextureId, (f32, f32)),
}

/// The figure of a master, from its own geometry: dropped on a scratch drawing and read back through the scene the pointer uses. `None`
/// when the engine has no such master.
pub fn figure_of(master: &MasterInfo) -> Option<Figure> {
    figure_in(&mut Session::new(), None, master)
}

/// Whether `master` is a built-in report master or one that stands for a group a rule builds: its drop places no shape of its own.
pub(crate) fn runs_report(master: &MasterInfo) -> bool {
    master.stencil.is_none() && master.report
}

/// The figure of `master` dropped on a new drawing of `session`; `stencil` is the stencil file's id in that session, for a master of one.
fn figure_in(session: &mut Session, stencil: Option<&str>, master: &MasterInfo) -> Option<Figure> {
    // A bundled stencil is closed by a new drawing, and reading it again for each tile would cost the read of the whole file: the drawing the session has is kept, and the drop is
    // taken back after the figure is read.
    let kept = stencil.is_some_and(|id| session.stencils().bundled_open(id).is_some());
    if !kept {
        session.execute("file.new", &json!({})).ok()?;
    }
    let page = session.document()?.pages.iter().next()?.id;
    let mut params = json!({"master": master.id, "page": page, "x": 5.0, "y": 4.0});
    if let (Some(stencil), Some(map)) = (stencil, params.as_object_mut()) {
        map.insert("stencil".to_owned(), json!(stencil));
    }
    // A report master places no shape of its own: its tile is its own figure, placed as a master is, and its report is never run for it.
    let report_master = stencil.is_none() && runs_report(master);
    let dropped = if report_master { Err(None) } else { session.execute("shape.drop", &params).map_err(Some) };
    let id = match dropped {
        Ok(dropped) => u32::try_from(dropped.get("id")?.as_u64()?).ok()?,
        // A built-in master whose drop on a bare page is refused (a Separator, which only splits a phase), and a report master, are drawn as
        // their own shape, placed as a master is.
        Err(_) if stencil.is_none() => {
            let spec = diacraft_engine::stencil::find_master(&master.id)?;
            session.edit("Tile", |doc| diacraft_engine::draw::drop_shape(doc, page, spec, 5.0, 4.0).map_err(|e| e.into_engine("shape.drop"))).ok()?.id
        }
        Err(_) => return None,
    };
    let scene = Scene::build_all(session.document()?, page, session.revision())?;
    if kept {
        session.execute("edit.undo", &json!({})).ok()?;
    }
    let item = scene.get(id)?;
    let (frame, paths) = drawn(&scene, item);
    let ends = master.directed_preview().then(|| master.ends.unwrap_or(Ends::PLAIN));
    tile_figure(frame, &paths, ends, master.stencil.is_none() && master.id == "arrows.four-way")
}

/// The figure of shape `id` on `page` of `doc`: its own outline in its box, read as a tile's figure is. `None` where it draws nothing.
pub(crate) fn figure_of_shape(doc: &diacraft_engine::doc::Document, page: u32, id: u32) -> Option<Figure> {
    let scene = Scene::build_all(doc, page, 0)?;
    let (frame, paths) = drawn(&scene, scene.get(id)?);
    tile_figure(frame, &paths, None, false)
}

/// The union of two boxes, each as its lower left and upper right corners.
fn union(a: (P, P), b: (P, P)) -> (P, P) {
    ((a.0.0.min(b.0.0), a.0.1.min(b.0.1)), (a.1.0.max(b.1.0), a.1.1.max(b.1.1)))
}

/// What the tile of a dropped shape is drawn from: the box to fit, and the paths in it (page inches, as the scene reads them). **Only what the page paints is drawn** ([`Item::painted_paths`]: a section that
/// is hidden, a shape with no line and no fill and a path with no stroke and no fill are left out, as the renderer leaves them), so the tile is the figure the shape draws and not the geometry it holds.
/// **A shape** is its own outline in its own frame. **A one-dimensional shape** is its outline in the box of its frame and its geometry together (a loop may go out farther than the line is long).
/// **A group** is the outlines of its members at every depth ([`members_of`]) with its own, in the box of them all: its frame is no outline, and a group master has nothing to draw there.
/// Of the paths painted, **those that can be seen on white paper** are drawn ([`seen_on_paper`]).
fn drawn(scene: &Scene, item: &Item) -> ((P, P), Vec<Vec<P>>) {
    let mut paths: Vec<(&Vec<P>, Ink)> = item.inked_paths().collect();
    let mut frame = item.frame;
    match item.kind {
        // A shape whose own box has no size, a figure that reaches out of an empty frame, is drawn in the box of what it paints.
        ItemKind::Shape if (frame.1.0 - frame.0.0).abs() <= 1.0e-9 && (frame.1.1 - frame.0.1).abs() <= 1.0e-9 => {
            frame = item.painted_bounds().unwrap_or(frame);
        }
        ItemKind::Shape => {}
        ItemKind::Connector => frame = item.painted_bounds().map_or(frame, |painted| union(frame, painted)),
        ItemKind::Group => {
            frame = item.painted_bounds().map_or(frame, |painted| union(frame, painted));
            for member in members_of(scene, item.id) {
                paths.extend(member.inked_paths());
                frame = member.painted_bounds().map_or(frame, |painted| union(frame, painted));
            }
        }
    }
    (frame, cut_to(seen_on_paper(paths), MAX_TILE_POINTS))
}

/// Of `paths`, in the order the page draws them, those a tile draws. **A tile draws lines and no fills**, so a path that the page gives no line and fills with the paper's own white is no part
/// of the figure: each valve of Pipes and Valves stands on such a box, which lets it cover the pipe under it, and the outline of that box is a closed box where the page shows an open bow tie.
/// **Over a colour** such a fill shows (a white detail of an icon) and stays, and a fill of a colour is seen by its edge. Where nothing at all would be left (the white box of a label), every
/// path stays, so that the tile still says where the shape is.
fn seen_on_paper(paths: Vec<(&Vec<P>, Ink)>) -> Vec<Vec<P>> {
    // The box round the colours painted so far.
    let mut colours: Option<(P, P)> = None;
    let seen: Vec<bool> = paths
        .iter()
        .map(|(path, ink)| {
            let here = geom::bounds_of(path.iter());
            let over_a_colour = here.zip(colours).is_some_and(|(a, b)| overlap(a, b));
            if ink.colour {
                colours = here.map(|here| colours.map_or(here, |before| union(before, here))).or(colours);
            }
            ink.line || ink.colour || over_a_colour
        })
        .collect();
    let none = !seen.contains(&true);
    paths.into_iter().zip(seen).filter(|(_, seen)| none || *seen).map(|((path, _), _)| path.clone()).collect()
}

/// Whether two boxes, each as its lower left and upper right corners, share some area.
fn overlap(a: (P, P), b: (P, P)) -> bool {
    a.0.0 < b.1.0 && b.0.0 < a.1.0 && a.0.1 < b.1.1 && b.0.1 < a.1.1
}

/// `paths` cut to `most` points in all: the paths in order, the one that crosses the limit shortened, and the rest left out.
fn cut_to(mut paths: Vec<Vec<P>>, most: usize) -> Vec<Vec<P>> {
    let mut left = most;
    paths.retain_mut(|path| {
        path.truncate(left);
        left = left.saturating_sub(path.len());
        !path.is_empty()
    });
    paths
}

/// The members of the group `group`, at every depth, in the order the scene read them (a later one is in front of an earlier one): at most [`MAX_TILE_MEMBERS`]. The scene lists
/// a member after the group it is in, so one pass finds them all.
fn members_of(scene: &Scene, group: u32) -> Vec<&Item> {
    let mut reached: HashSet<u32> = HashSet::from([group]);
    let mut found: Vec<&Item> = Vec::new();
    for member in &scene.members {
        if found.len() >= MAX_TILE_MEMBERS {
            break;
        }
        if member.parent.is_some_and(|parent| reached.contains(&parent)) {
            reached.insert(member.id);
            found.push(member);
        }
    }
    found
}

/// The figure of a tile from what a master draws: the `frame` that holds it, its `paths` (closed ones are areas, open ones lines) and, for a one-dimensional master of the engine's
/// own, its `ends` (the marks `tile_ends.rs` puts on the open paths, and the pattern). The longer side of the box is 1 and y runs up. `None` when there is nothing to draw, or no box.
pub(crate) fn tile_figure(frame: (P, P), paths: &[Vec<P>], ends: Option<Ends>, separate_strokes: bool) -> Option<Figure> {
    let (lo, hi) = frame;
    let (w, h) = ((hi.0 - lo.0).abs(), (hi.1 - lo.1).abs());
    let longest = w.max(h);
    if !(w.is_finite() && h.is_finite() && longest > 1.0e-9) {
        return None;
    }
    let fit = |p: &P| ((p.0 - lo.0) / longest, (p.1 - lo.1) / longest);
    let (mut areas, mut lines) = (Vec::new(), Vec::new());
    let mut work = FILL_WORK;
    for path in paths {
        let points: Vec<P> = path.iter().map(fit).collect();
        let closed = points.len() >= 4 && points.first().zip(points.last()).is_some_and(|(a, b)| geom::distance(*a, *b) < 1.0e-6);
        if closed {
            let triangles = geom::triangulate_within(&points, &mut work);
            areas.push((points, triangles));
        } else if points.len() >= 2 {
            lines.push(points);
        }
    }
    let (fills, marks) = ends.map_or_else(Default::default, |ends| {
        let decor = tile_ends::decorate(&mut lines, ends);
        (decor.fills, decor.strokes)
    });
    let pattern = ends.map_or(1, |ends| ends.pattern);
    let drawn = !areas.is_empty() || !lines.is_empty() || !fills.is_empty() || !marks.is_empty();
    drawn.then_some(Figure { aspect: (w / longest, h / longest), areas, lines, separate_strokes, pattern, fills, marks })
}

pub mod cache;
pub mod metrics;
#[cfg(test)]
pub(crate) mod render_agreement;
pub mod selection;
pub mod stack;
pub mod tree;

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    /// A bundled stencil is listed as built in and its masters are a file's: each is dropped by the stencil's id, and its outline is read from a session that opened it by
    /// its id. A master that stands for a group a rule builds is drawn from its own figure, as a report master is.
    #[test]
    fn a_bundled_stencil_is_dropped_by_its_id_and_a_built_master_is_not_run_for_its_tile() {
        let mut session = Session::new();
        session.execute("stencil.open", &json!({"id": "residential-electrical-clipart"})).unwrap();
        let stencils = parse(&session.execute("stencil.list", &json!({})).unwrap());
        let held = stencils.iter().find(|s| s.id == "residential-electrical-clipart").unwrap();
        assert!(held.builtin && !held.folders.is_empty(), "it stands in its folder of More Shapes");
        assert!(!held.masters.is_empty() && held.masters.iter().all(|m| m.stencil.as_deref() == Some("residential-electrical-clipart")));
        // Both outlines are read from one session, which stays as it was between them.
        let mut scratch = Scratch::open_bundled("residential-electrical-clipart", &session).unwrap();
        for master in &held.masters {
            assert!(scratch.figure(master).is_some(), "{}", master.name);
        }
        assert_eq!(scratch.session.document().unwrap().pages.iter().next().unwrap().shapes.len(), 0);
        assert!(Scratch::open_bundled("no-such", &session).is_none());

        let built = parse(
            &json!({"stencils": [{"id": "g", "name": "G", "builtin": true, "masters": [{"id": "rectangle", "name": "Key", "built": "planting-key"}]}]}),
        );
        assert!(runs_report(&built[0].masters[0]), "its drop places no shape of its own");
    }

    /// The master `name` of the bundled stencil that holds it, which is looked up in the table, and its figure.
    fn bundled_figure(name: &str) -> Figure {
        let (stencil, master) = diacraft_engine::stencil::bundled_rows::rows()
            .iter()
            .find_map(|row| {
                let mut session = Session::new();
                session.execute("stencil.open", &json!({"id": row.id})).unwrap();
                let list = parse(&session.execute("stencil.list", &json!({})).unwrap());
                let master = list.iter().find(|s| s.id == row.id)?.masters.iter().find(|m| m.name == name)?.clone();
                Some((row.id, master))
            })
            .unwrap();
        Scratch::open_bundled(stencil, &Session::new()).unwrap().figure(&master).unwrap()
    }

    /// How much more the triangles of an area cover than the ring of it encloses, in shares of the figure's box: 0 where the fill is the ring and no more.
    fn overshoot((points, triangles): &(Vec<P>, Vec<[usize; 3]>)) -> f64 {
        let ring = points.windows(2).map(|w| w[0].0 * w[1].1 - w[1].0 * w[0].1).sum::<f64>().abs() / 2.0;
        let covered: f64 = triangles
            .iter()
            .map(|t| {
                let (a, b, c) = (points[t[0]], points[t[1]], points[t[2]]);
                ((b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)).abs() / 2.0
            })
            .sum();
        covered - ring
    }

    /// The fill of a crop is its rings: Almond joins holes to its outlines by bridges, and the triangles of each ring cover it and no more. Thyme has one ring that is still cut as a fan, the
    /// one of the bundled crops that is, and it is the one the fill spills from (docs/gaps.md).
    #[test]
    fn a_crops_fill_covers_its_rings_and_no_more() {
        for area in &bundled_figure("Almond").areas {
            assert!(overshoot(area).abs() < 1.0e-7, "Almond: a ring of {} corners covers {} more than itself", area.0.len(), overshoot(area));
        }
        let thyme = bundled_figure("Thyme");
        assert!(thyme.areas.iter().all(|(points, triangles)| triangles.len() == points.len() - 3), "every ring has its triangles, ear or fan");
        let spills: Vec<f64> = thyme.areas.iter().map(overshoot).filter(|more| more.abs() >= 1.0e-7).collect();
        assert!(spills.len() == 1 && spills[0] > 0.0 && spills[0] < 0.11, "{spills:?}");
    }

    /// A crop is a group of art members whose outlines are `PolylineTo` rows: the outline of a tile is every ring of them, closed and filled. Lion's Mane Mushroom has the
    /// longest ring of the crops, 2,593 points, which is past the 2,000 the scene reads of a shape's other rows. The stencil that holds a crop is looked up in the bundled table.
    #[test]
    fn a_crop_outline_holds_every_ring_of_its_art_closed() {
        for (name, longest) in [("Carrot", None), ("Lion\u{2019}s Mane Mushroom", Some(2593))] {
            let figure = bundled_figure(name);
            assert!(figure.lines.is_empty(), "{name}: every ring comes back to where it began: {} do not", figure.lines.len());
            assert!(!figure.areas.is_empty(), "{name}: an outline");
            for (points, triangles) in &figure.areas {
                assert!(points.len() >= 4 && !triangles.is_empty(), "{name}: a ring with {} points and {} triangles", points.len(), triangles.len());
            }
            if let Some(longest) = longest {
                assert_eq!(figure.areas.iter().map(|(p, _)| p.len()).max(), Some(longest), "{name}: its longest ring is whole");
            }
        }
    }

    #[test]
    fn the_engines_list_is_read_as_it_is_given_and_nothing_in_it_is_trusted() {
        let list = json!({"stencils": [
            {"id": "basic", "name": "Basic Shapes", "masters": [{"id": "rectangle", "name": "Rectangle", "width": 1.5, "height": 1.0}]},
            {"id": "two", "name": "Second", "masters": [{"id": "a", "name": "A\u{1b}[31m", "width": -3, "height": "tall"}, {"name": "no id"}]},
            {"name": "no id"},
            "not a stencil"
        ]});
        let stencils = parse(&list);
        assert_eq!(stencils.len(), 2);
        assert_eq!(
            stencils[0].masters,
            [MasterInfo {
                id: "rectangle".into(),
                name: "Rectangle".into(),
                width: 1.5,
                height: 1.0,
                one_d: false,
                autoconnect: true,
                part: false,
                report: false,
                stencil: None,
                member_of: None,
                icon: false,
                home: None,
                ends: None,
                prompt: None,
                pattern: None
            }]
        );
        assert_eq!(stencils[1].masters.len(), 1, "a master with no id is left out");
        assert_eq!(stencils[1].masters[0].name, "A[31m", "control characters do not reach the screen");
        assert_eq!((stencils[1].masters[0].width, stencils[1].masters[0].height), (1.0, 1.0), "a size that is not a size is a unit");
        assert!(parse(&json!({})).is_empty() && parse(&json!(null)).is_empty());
        let many = json!({"stencils": (0..=MAX_STENCILS).map(|i| json!({"id": format!("s{i}"), "name": "S", "masters": []})).collect::<Vec<_>>()});
        assert_eq!(parse(&many).len(), MAX_STENCILS);
    }

    #[test]
    fn a_stencil_file_is_listed_with_its_ids_for_a_drop_its_icons_and_without_its_hidden_masters() {
        let list = json!({"stencils": [
            {"id": "basic", "name": "Basic Shapes", "builtin": true, "masters": [{"id": "rectangle", "name": "Rectangle", "width": 1.0, "height": 1.0, "hidden": false, "icon": null}]},
            {"id": "file-1", "name": "Mine", "builtin": false, "masters": [
                {"id": "5", "name": "Box", "width": 2.0, "height": 1.0, "hidden": false, "icon": {"format": "ico", "bytes": 120}},
                {"id": "6", "name": "Secret", "width": 1.0, "height": 1.0, "hidden": true, "icon": null},
                {"id": "7", "name": "Line", "width": 1.0, "height": 0.0, "hidden": false, "icon": null}
            ]}
        ]});
        let stencils = parse(&list);
        assert!(stencils[0].builtin && !stencils[1].builtin);
        assert_eq!(stencils[0].masters[0].stencil, None, "a built-in master is dropped by its id alone");
        let names: Vec<&str> = stencils[1].masters.iter().map(|m| m.name.as_str()).collect();
        assert_eq!(names, ["Box", "Line"], "a hidden master is not a tile");
        assert!(stencils[1].masters.iter().all(|m| m.stencil.as_deref() == Some("file-1")));
        assert_eq!((stencils[1].masters[0].icon, stencils[1].masters[1].icon), (true, false));
        assert_ne!(stencils[0].masters[0].key(), stencils[1].masters[0].key());
        let key_of = |stencil: &str, id: &str| {
            MasterInfo {
                id: id.into(),
                name: "x".into(),
                width: 1.0,
                height: 1.0,
                one_d: false,
                autoconnect: true,
                part: false,
                report: false,
                stencil: Some(stencil.into()),
                member_of: None,
                icon: false,
                home: None,
                ends: None,
                prompt: None,
                pattern: None,
            }
            .key()
        };
        assert_ne!(key_of("file-1", "5"), key_of("file-2", "5"), "two stencils may have a master of one id");
        let many = json!({"stencils": [{"id": "f", "name": "F", "builtin": false, "masters": (0..3_000).map(|i| json!({"id": i.to_string(), "name": "m"})).collect::<Vec<_>>()}]});
        assert_eq!(parse(&many)[0].masters.len(), MAX_MASTERS);
    }

    #[test]
    fn the_engines_own_stencils_are_listed_with_their_masters() {
        let stencils = builtin();
        let names: Vec<&str> = stencils.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names.first().copied(), Some("Basic Shapes"), "{names:?}");
        assert!(stencils.iter().all(|s| !s.masters.is_empty()), "{stencils:?}");
        let all: Vec<&str> = stencils.iter().flat_map(|s| s.masters.iter().map(|m| m.name.as_str())).collect();
        for name in ["Rectangle", "Diamond"] {
            assert!(all.contains(&name), "{name} in {all:?}");
        }
    }

    /// The tile and the drag ghost are drawn from a drop of the master (`figure_of`), so a Down Ribbon's, whose root holds `FlipY` 1, is its Up master's turned over top to bottom
    /// (S-R9, S-R10).
    #[test]
    fn a_down_ribbons_tile_is_its_up_ribbons_turned_over() {
        let masters = render_agreement::every_builtin_master();
        let figure = |id: &str| figure_of(masters.iter().find(|m| m.id == id).unwrap()).unwrap();
        let near = |a: P, b: P| (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6;
        for (up, down) in [("decorative.ribbon", "decorative.down-ribbon"), ("decorative.curved-up-ribbon", "decorative.curved-down-ribbon")] {
            let (a, b) = (figure(up), figure(down));
            assert!(near(a.aspect, b.aspect), "{down}: {:?} against {:?}", b.aspect, a.aspect);
            assert_eq!(a.areas.len(), 3, "{up}: the front panel and a tail at each end");
            assert_eq!(a.areas.len(), b.areas.len(), "{down}");
            let mut unlike_upright = false;
            for ((x, _), (y, _)) in a.areas.iter().zip(&b.areas) {
                assert_eq!(x.len(), y.len(), "{down}");
                assert!(x.iter().zip(y).all(|(p, q)| near((p.0, a.aspect.1 - p.1), *q)), "{down}: {x:?} turned over is not {y:?}");
                unlike_upright |= !x.iter().zip(y).all(|(p, q)| near(*p, *q));
            }
            assert!(unlike_upright, "{down}: the tile is not the Up master's own");
        }
    }

    #[test]
    fn a_master_is_drawn_from_its_own_outline_and_a_diamond_from_its_four_corners() {
        let diamond = stencils_master("Diamond");
        let figure = figure_of(&diamond).expect("the engine has a diamond");
        assert_eq!(figure.areas.len(), 1);
        let (points, triangles) = &figure.areas[0];
        assert_eq!(points.len(), 5, "four corners, and the first again to close it");
        assert_eq!(triangles.len(), 2);
        // The listing sizes the master for the system's measurement region when there is no drawing, and the Diamond has a size for each: the longer side is 1.
        let want = (1.0, diamond.height / diamond.width);
        assert!(diamond.width > diamond.height, "{diamond:?}");
        assert!((figure.aspect.0 - want.0).abs() < 1e-9 && (figure.aspect.1 - want.1).abs() < 1e-9, "the longer side is 1: {:?}", figure.aspect);
        // A master that is not there has no outline.
        assert!(
            figure_of(&MasterInfo {
                id: "no_such_master".into(),
                name: "x".into(),
                width: 1.0,
                height: 1.0,
                one_d: false,
                autoconnect: true,
                part: false,
                report: false,
                stencil: None,
                member_of: None,
                icon: false,
                home: None,
                ends: None,
                prompt: None,
                pattern: None
            })
            .is_none()
        );
    }

    #[test]
    fn batch_previews_keep_concavity_open_store_and_connector_direction() {
        let all = builtin();
        let master = |id: &str| all.iter().flat_map(|s| &s.masters).find(|m| m.id == id).unwrap();
        // The first batch's level Data Flow with its solid arrowhead (slants the shipped one and gives it end 13): a test-only legacy master.
        let _legacy = diacraft_engine::stencil::synthetic::legacy::install();
        let shipped = master("gane-sarson.data-flow");
        let flow = &MasterInfo {
            id: "legacy.gane-sarson.data-flow".to_owned(),
            width: 1.5,
            height: 0.0,
            ends: Some(Ends { begin: 0, end: 4, pattern: 1 }),
            ..shipped.clone()
        };
        assert!(flow.one_d);
        let imported = MasterInfo { stencil: Some("file-1".into()), ..flow.clone() };
        assert!(!imported.directed_preview(), "an imported master never acquires the built-in arrow cue");
        assert_eq!(flow.height, 0.0);
        let figure = figure_of(flow).unwrap();
        assert!(figure.areas.is_empty());
        assert_eq!(figure.lines.len(), 1, "the shaft");
        assert_eq!((figure.fills.len(), figure.marks.len()), (1, 0), "and the solid triangle that end 4 is");
        let (head, triangles) = &figure.fills[0];
        assert_eq!((head.len(), triangles.len()), (4, 1), "three corners and the first again");
        assert!(geom::distance(head[0], (1.0, 0.0)) < 1.0e-9, "its tip is on the line's end, at the right of the figure: {head:?}");
        assert!(
            head[1].0 < 1.0 - 0.17 && head[2].0 < 1.0 - 0.17 && (head[1].1 - head[2].1).abs() > 0.17,
            "its back is 0.18 behind the tip and as wide: {head:?}"
        );
        let four_way = master("arrows.four-way");
        assert!(figure_of(four_way).unwrap().separate_strokes);
        let imported_four_way = MasterInfo { stencil: Some("file-1".into()), ..four_way.clone() };
        assert!(!figure_of(&imported_four_way).unwrap().separate_strokes, "an imported id never takes the built-in join treatment");
        let store = figure_of(master("gane-sarson.data-store")).unwrap();
        // Gane-Sarson's Data Store is still one open path of three sides (M18).
        assert!(store.areas.is_empty());
        assert_eq!(store.lines.len(), 1);
        assert_eq!(store.lines[0].len(), 4);
        assert_ne!(store.lines[0].first(), store.lines[0].last(), "right side stays open");
        for id in ["decorative.star-5", "decorative.heart", "decorative.cross", "arrows.right", "arrows.four-way"] {
            let figure = figure_of(master(id)).unwrap();
            assert_eq!(figure.areas.len(), 1, "{id}");
            let (points, triangles) = &figure.areas[0];
            assert_eq!(triangles.len(), points.len() - 3, "{id}: a concave polygon is triangulated fully");
        }
    }

    #[test]
    fn a_one_dimensional_masters_ends_are_read_from_the_list_and_nothing_in_it_is_trusted() {
        let list = json!({"stencils": [{"id": "s", "name": "S", "masters": [
            {"id": "a", "name": "A", "width": 1.5, "height": 0.0, "one_d": true, "ends": {"begin": 22, "end": 4, "pattern": 2}},
            {"id": "b", "name": "B", "width": 1.5, "height": 0.0, "one_d": true},
            {"id": "c", "name": "C", "width": 1.5, "height": 0.0, "one_d": true, "ends": "junk"},
            {"id": "d", "name": "D", "width": 1.0, "height": 1.0, "ends": {"begin": 3, "end": 3, "pattern": 1}},
            {"id": "e", "name": "E", "width": 1.5, "height": 0.0, "one_d": true, "ends": {"begin": 1000, "end": -4, "pattern": "dash"}}
        ]}]});
        let masters = &parse(&list)[0].masters;
        assert_eq!(masters[0].ends, Some(Ends { begin: 22, end: 4, pattern: 2 }));
        assert!(masters[0].directed_preview(), "a built-in one-dimensional master has its ends drawn");
        assert_eq!(masters[1].ends, None, "a list that says nothing gives none");
        assert!(masters[1].directed_preview(), "and the master is drawn as a plain line");
        assert_eq!(masters[2].ends, None, "an entry that is no object gives none");
        assert!(!masters[3].directed_preview(), "a two-dimensional master has no line ends to draw, whatever its entry says");
        assert_eq!(masters[4].ends, Some(Ends::PLAIN), "numbers that are none are no mark and a solid line");
        // A master of a stencil file keeps its own outline.
        let file = json!({"stencils": [{"id": "file-1", "name": "F", "builtin": false, "masters": [
            {"id": "1", "name": "Line", "width": 1.5, "height": 0.0, "one_d": true, "ends": {"begin": 4, "end": 4, "pattern": 1}}
        ]}]});
        assert!(!parse(&file)[0].masters[0].directed_preview(), "a file's master is never given the marks of a list");
    }

    #[test]
    fn every_one_dimensional_master_the_engine_has_is_drawn_with_the_marks_its_list_gives_it_inside_its_card() {
        let mut seen = 0;
        for stencil in builtin() {
            for master in stencil.masters.iter().filter(|m| m.one_d) {
                seen += 1;
                let ends = master.ends.unwrap_or_else(|| panic!("{}: the list gives a one-dimensional master its ends", master.id));
                let figure = figure_of(master).unwrap_or_else(|| panic!("{} has no figure", master.id));
                assert_eq!(figure.pattern, ends.pattern, "{}: the line has the pattern the list gives", master.id);
                let marked = !figure.fills.is_empty() || !figure.marks.is_empty();
                assert_eq!(marked, ends.begin != 0 || ends.end != 0, "{}: marks for the ends the list gives: {ends:?}", master.id);
                let all = figure
                    .areas
                    .iter()
                    .flat_map(|a| a.0.iter())
                    .chain(figure.lines.iter().flatten())
                    .chain(figure.fills.iter().flat_map(|f| f.0.iter()))
                    .chain(figure.marks.iter().flatten());
                for p in all {
                    assert!(
                        p.0.is_finite() && p.1.is_finite() && p.0 > -0.3 && p.0 < 1.3 && p.1 > -0.3 && p.1 < 1.3,
                        "{}: {p:?} is off its card",
                        master.id
                    );
                }
            }
        }
        assert!(seen >= 1, "the Data Flow is one");
    }

    #[test]
    fn a_figure_has_marks_on_its_open_paths_in_the_box_of_its_geometry_and_none_on_a_closed_one() {
        // A hook that goes out 0.45 over a line 0.3 long, with a solid triangle at its end: the box is that of the geometry.
        let hook = vec![(0.0, 0.0), (0.0, 0.45), (0.3, 0.45), (0.3, 0.0)];
        let box_of_the_hook = ((0.0, 0.0), (0.3, 0.45));
        let figure = tile_figure(box_of_the_hook, &[hook], Some(Ends { begin: 0, end: 4, pattern: 3 }), false).unwrap();
        assert!((figure.aspect.0 - 0.3 / 0.45).abs() < 1.0e-9 && (figure.aspect.1 - 1.0).abs() < 1.0e-9, "{:?}", figure.aspect);
        assert_eq!(figure.pattern, 3);
        let (head, _) = &figure.fills[0];
        assert!(geom::distance(head[0], (0.3 / 0.45, 0.0)) < 1.0e-9, "the tip is on the last vertex: {head:?}");
        assert!(
            head[1..3].iter().all(|p| (p.1 - 2.0 * tile_ends::UNIT).abs() < 1.0e-9),
            "and the head lies up the last leg, which runs down: {head:?}"
        );
        // A closed path has no ends.
        let square = vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)];
        let figure = tile_figure(((0.0, 0.0), (1.0, 1.0)), &[square], Some(Ends { begin: 4, end: 4, pattern: 1 }), false).unwrap();
        assert_eq!((figure.areas.len(), figure.lines.len(), figure.fills.len(), figure.marks.len()), (1, 0, 0, 0));
        // Nothing to draw, or no box.
        assert!(tile_figure(((0.0, 0.0), (1.0, 1.0)), &[], Some(Ends::PLAIN), false).is_none());
        assert!(tile_figure(((0.0, 0.0), (0.0, 0.0)), &[vec![(0.0, 0.0), (1.0, 0.0)]], None, false).is_none());
        assert!(tile_figure(((0.0, 0.0), (f64::NAN, 1.0)), &[vec![(0.0, 0.0), (1.0, 0.0)]], None, false).is_none());
    }

    /// A page with `count` rectangles grouped, and the group's `ID`.
    fn grouped(count: usize) -> (Session, u32, u32) {
        let mut session = Session::new();
        session.execute("file.new", &json!({})).unwrap();
        let page = session.document().unwrap().pages.iter().next().unwrap().id;
        let mut ids = Vec::new();
        for k in 0..count {
            let at = json!({"master": "rectangle", "page": page, "x": 1.0 + 0.01 * k as f64, "y": 4.0});
            ids.push(session.execute("shape.drop", &at).unwrap()["id"].as_u64().unwrap());
        }
        let group = session.execute("shape.group", &json!({"ids": ids, "page": page})).unwrap()["id"].as_u64().unwrap();
        (session, page, u32::try_from(group).unwrap())
    }

    #[test]
    fn a_group_is_drawn_to_its_members_at_every_depth_in_the_box_of_them_all() {
        let (mut session, page, inner) = grouped(2);
        let outer = {
            let third =
                session.execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 6.0, "y": 4.0})).unwrap()["id"].as_u64().unwrap();
            session.execute("shape.group", &json!({"ids": [inner, third], "page": page})).unwrap()["id"].as_u64().unwrap()
        };
        let scene = Scene::build_all(session.document().unwrap(), page, session.revision()).unwrap();
        let item = scene.get(u32::try_from(outer).unwrap()).unwrap();
        assert_eq!(item.kind, ItemKind::Group);
        assert!(item.outline.is_empty(), "a group has no geometry of its own");
        let (frame, paths) = drawn(&scene, item);
        assert_eq!(paths.len(), 3, "the three rectangles, two of them in the group inside: {paths:?}");
        let members = members_of(&scene, u32::try_from(outer).unwrap());
        assert_eq!(members.len(), 4, "the inner group, its two members and the third rectangle");
        let box_of = members.iter().fold(item.frame, |b, m| union(b, m.bounds));
        assert_eq!(frame, box_of, "the box of the group and every member");
        let figure = tile_figure(frame, &paths, None, false).unwrap();
        assert_eq!(figure.areas.len(), 3, "each member a closed outline, and no box of the group's own");
    }

    #[test]
    fn a_hostile_group_is_drawn_to_the_caps_and_no_further() {
        let (session, page, group) = grouped(MAX_TILE_MEMBERS + 44);
        let scene = Scene::build_all(session.document().unwrap(), page, session.revision()).unwrap();
        let item = scene.get(group).unwrap();
        assert_eq!(members_of(&scene, group).len(), MAX_TILE_MEMBERS, "the members read are capped");
        let (_, paths) = drawn(&scene, item);
        assert_eq!(paths.len(), MAX_TILE_MEMBERS);
        // The points: the paths in order, the one that crosses the limit shortened, the rest left out.
        let long: Vec<Vec<P>> = (0..10).map(|_| (0..5_000).map(|k| (f64::from(k), 0.0)).collect()).collect();
        let cut = cut_to(long.clone(), 12_000);
        assert_eq!(cut.iter().map(Vec::len).collect::<Vec<_>>(), [5_000, 5_000, 2_000]);
        assert_eq!(cut_to(long.clone(), 0), Vec::<Vec<P>>::new());
        assert_eq!(cut_to(long, usize::MAX).len(), 10);
        assert!(cut_to(vec![vec![], vec![(0.0, 0.0)]], 5).len() == 1, "an empty path is left out");
    }

    /// A white fill with no line is no part of a tile, unless a colour lies under it or it is all there is.
    #[test]
    fn a_white_fill_with_no_line_is_drawn_only_over_a_colour_or_alone() {
        let square = |at: f64, side: f64| vec![(at, at), (at + side, at), (at + side, at + side), (at, at + side), (at, at)];
        let (big, small, apart) = (square(0.0, 4.0), square(1.0, 1.0), square(9.0, 1.0));
        let white = Ink { line: false, colour: false };
        let colour = Ink { line: false, colour: true };
        let cases = [
            ("a box behind a line figure goes", vec![(&big, white), (&small, Ink::LINE)], vec![&small]),
            ("a white fill over a line goes", vec![(&big, Ink::LINE), (&small, white)], vec![&big]),
            ("a white detail over a colour stays", vec![(&big, colour), (&small, white)], vec![&big, &small]),
            ("a colour painted over the white afterwards does not show it", vec![(&big, white), (&small, colour)], vec![&small]),
            ("nor does a colour beside it", vec![(&big, colour), (&apart, white)], vec![&big]),
            ("alone, it is all the tile has to show", vec![(&big, white), (&small, white)], vec![&big, &small]),
            ("nothing is nothing", Vec::new(), Vec::new()),
        ];
        for (what, given, kept) in cases {
            assert_eq!(seen_on_paper(given), kept.into_iter().cloned().collect::<Vec<_>>(), "{what}");
        }
    }

    fn stencils_master(name: &str) -> MasterInfo {
        builtin().into_iter().flat_map(|s| s.masters).find(|m| m.name == name).unwrap()
    }

    /// Every master of every stencil has an outline to draw, and the round ones are round: a terminator's ends are walked, not cut off.
    #[test]
    fn every_master_the_engine_has_can_be_drawn_and_a_round_end_is_round() {
        for stencil in builtin() {
            for master in &stencil.masters {
                let figure = figure_of(master).unwrap_or_else(|| panic!("{} has no outline", master.name));
                assert!(!figure.areas.is_empty() || !figure.lines.is_empty(), "{}", master.name);
                // The side corners of the observed Pentagon, Hexagon and Heptagon, with their points, stand just outside their boxes (M7).
                let out = match master.id.as_str() {
                    "pentagon" => 0.03,
                    "hexagon" => 0.08,
                    "heptagon" => 0.015,
                    _ => 0.01,
                };
                for (points, _) in &figure.areas {
                    assert!(
                        points.iter().all(|p| p.0.is_finite() && p.1.is_finite() && p.0 > -out && p.0 < 1.0 + out),
                        "{}: {points:?}",
                        master.name
                    );
                }
            }
        }
        let terminator = figure_of(&stencils_master("Start/End")).unwrap();
        assert!(terminator.areas[0].0.len() > 16, "a stadium's ends are many small pieces: {}", terminator.areas[0].0.len());
    }

    fn listed(id: &str, name: &str, masters: &[(&str, &str)], file: bool) -> serde_json::Value {
        json!({"id": id, "name": name, "builtin": !file, "masters": masters.iter().map(|(i, n)| json!({"id": i, "name": n, "width": 1.0, "height": 1.0})).collect::<Vec<_>>()})
    }

    #[test]
    fn the_quick_shapes_of_a_stencil_go_first_in_their_order_and_the_quick_stencil_gathers_them() {
        let mut list = parse(&json!({"stencils": [
            listed("basic", "Basic Shapes", &[("a", "A"), ("b", "B"), ("c", "C"), ("d", "D")], false),
            listed("file-1", "Mine", &[("1", "One"), ("2", "Two")], true),
        ]}));
        let answer = json!({"stencils": [
            {"stencil": "basic", "name": "Basic Shapes", "builtin": true, "customized": true, "masters": [{"id": "c", "name": "C"}, {"id": "a", "name": "A"}, {"id": "zzz", "name": "Gone"}, {"id": "c", "name": "C"}]},
            {"stencil": "file-1", "name": "Mine", "builtin": false, "customized": false, "masters": [{"id": "2", "name": "Two"}]},
            {"stencil": "unknown", "name": "No such", "builtin": true, "masters": [{"id": "q", "name": "Q"}]},
        ]});
        let quick = apply_quick(&mut list, &answer).unwrap();
        let names: Vec<&str> = list[0].masters.iter().map(|m| m.name.as_str()).collect();
        assert_eq!(names, ["C", "A", "B", "D"], "the group first, in its order, the rest as they were");
        assert_eq!((list[0].quick, list[0].customized), (2, true), "a master the list does not have, and a repeat, are not counted");
        assert_eq!((list[1].quick, list[1].customized), (1, false));
        assert_eq!(list[1].masters[0].name, "Two");
        // The Quick Shapes stencil: every group's masters, each told which stencil it is in, and the ones of a stencil file dropped by that file.
        assert_eq!((quick.kind, quick.id.as_str(), quick.name.as_str()), (Kind::Quick, QUICK_ID, "Quick Shapes"));
        assert!(quick.is_gathered());
        let homes: Vec<(&str, &str)> = quick.masters.iter().map(|m| (m.home.as_ref().unwrap().id.as_str(), m.id.as_str())).collect();
        assert_eq!(homes, [("basic", "c"), ("basic", "a"), ("basic", "zzz"), ("basic", "c"), ("file-1", "2"), ("unknown", "q")]);
        assert_eq!(quick.masters[4].stencil.as_deref(), Some("file-1"));
        assert_eq!(quick.masters[0].stencil, None);
        // An answer with no stencils is no Quick Shapes stencil.
        assert!(apply_quick(&mut list, &json!({})).is_none());
    }

    #[test]
    fn what_a_stencil_offers_is_its_first_four_quick_shapes_that_are_not_connectors_or_its_first_four_masters() {
        let mut list = parse(&json!({"stencils": [json!({"id": "s", "name": "S", "builtin": true, "masters": [
            {"id": "1", "name": "One"}, {"id": "2", "name": "Two", "one_d": true, "height": 0.0}, {"id": "3", "name": "Three"}, {"id": "4", "name": "Four"},
            {"id": "5", "name": "Five"}, {"id": "6", "name": "Six"}, {"id": "7", "name": "Seven"}]})]}));
        let names = |l: &[StencilInfo]| l[0].offer().into_iter().map(|m| m.name.clone()).collect::<Vec<_>>();
        // Nothing set: the first four that are not connectors.
        assert_eq!(names(&list), ["One", "Three", "Four", "Five"]);
        // A group of three: the Quick Shapes that are not connectors, which may be fewer than four (the strip is not filled from the rest).
        list[0].quick = 3;
        assert_eq!(names(&list), ["One", "Three"]);
        // A group that holds only a connector offers the stencil's own first four.
        list[0].masters.swap(0, 1);
        list[0].quick = 2;
        assert_eq!(names(&list), ["One"], "the connector in the group is not offered, and nothing is added from the rest");
        list[0].quick = 1;
        assert_eq!(names(&list), ["One", "Three", "Four", "Five"], "a group of a connector alone is no group");
    }

    #[test]
    fn a_hostile_group_costs_one_pass_and_is_capped() {
        let masters: Vec<(String, String)> = (0..3_000).map(|i| (i.to_string(), format!("M{i}"))).collect();
        let refs: Vec<(&str, &str)> = masters.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        let mut list = parse(&json!({"stencils": [listed("big", "Big", &refs, true)]}));
        // A group naming the same master over and over, and masters that are not there.
        let ids: Vec<serde_json::Value> =
            (0..50_000).map(|i| json!({"id": if i % 2 == 0 { "7".to_owned() } else { format!("x{i}") }, "name": "N"})).collect();
        let answer = json!({"stencils": [{"stencil": "big", "name": "Big", "builtin": false, "customized": true, "masters": ids}]});
        let quick = apply_quick(&mut list, &answer).unwrap();
        assert_eq!(list[0].quick, 1);
        assert_eq!(list[0].masters.len(), MAX_MASTERS, "the list is as long as it was");
        assert!(quick.masters.len() <= MAX_MASTERS);
        assert_eq!(list[0].masters[0].id, "7");
    }

    #[test]
    fn the_search_results_are_read_with_nothing_in_them_trusted() {
        let answer = json!({"text": "ar\u{1b}row", "matches": 3, "complete": false, "notes": ["one\u{7}", "two"], "results": [
            {"id": "arrows", "name": "Arrow Shapes", "builtin": true, "masters": [{"id": "arrows.right", "name": "Right Arrow", "width": 1.5, "height": 0.8}]},
            {"id": "file-2", "name": "Mine", "builtin": false, "masters": [{"id": "9", "name": "Hidden arrow", "hidden": true}, {"id": "10", "name": "Arrow Two"}]},
            {"name": "no id"}, "not a group"
        ]});
        let found = parse_search(&answer).unwrap();
        assert_eq!((found.text.as_str(), found.matches, found.complete), ("arrow", 3, false));
        assert_eq!(found.notes, ["one", "two"]);
        assert!(found.more.is_empty(), "a new search has had no press of More results");
        assert_eq!((found.stencil.kind, found.stencil.id.as_str(), found.stencil.name.as_str()), (Kind::Search, SEARCH_ID, "Search Results"));
        let ids: Vec<&str> = found.stencil.masters.iter().map(|m| m.id.as_str()).collect();
        assert_eq!(ids, ["arrows.right", "10"], "a hidden master is left out");
        assert_eq!(found.stencil.masters[1].stencil.as_deref(), Some("file-2"));
        assert_eq!(found.stencil.masters[1].home.as_ref().map(|h| h.name.as_str()), Some("Mine"));
        assert!(parse_search(&json!({})).is_none());
        // Past the cap: a list of masters is cut as a stencil's is.
        let many = json!({"results": [{"id": "f", "name": "F", "builtin": false, "masters": (0..3_000).map(|i| json!({"id": i.to_string(), "name": "m"})).collect::<Vec<_>>()}]});
        assert_eq!(parse_search(&many).unwrap().stencil.masters.len(), MAX_MASTERS);
    }
}

#[cfg(kani)]
mod kani_proofs {
    //! Whether two boxes of a tile's paths share area (`overlap`), for every `f64` corner: the same either way round, true exactly when the insides of two
    //! boxes with area meet, and false for boxes apart or touching at an edge.
    //!
    //! **Not a law:** that a box of no area (no width or no height) overlaps no box. A line's box lying across a colour's box overlaps it, as the tile wants (a line path over a
    //! colour is over it): a box of no width, (1, 0) to (1, 2), against (0, 0) to (2, 2) gives true.
    use super::*;

    /// A box of any four `f64` corners, NaN and the infinities included.
    fn any_box() -> (P, P) {
        ((kani::any(), kani::any()), (kani::any(), kani::any()))
    }

    /// `overlap` for **every** two boxes: the same either way round.
    #[kani::proof]
    fn two_boxes_overlap_alike_either_way_round() {
        let (a, b) = (any_box(), any_box());
        let over = overlap(a, b);
        assert!(over == overlap(b, a));
        kani::cover!(over, "boxes that overlap");
        kani::cover!(!over, "boxes that do not");
    }

    /// `overlap` for every two boxes with area (each corner below and left of the other, so no NaN): true exactly when their insides meet, that is when on each axis the higher of
    /// the two lower edges is below the lower of the two upper edges.
    #[kani::proof]
    fn boxes_with_area_overlap_exactly_when_their_insides_meet() {
        let (a, b) = (any_box(), any_box());
        kani::assume((a.0.0 < a.1.0) & (a.0.1 < a.1.1) & (b.0.0 < b.1.0) & (b.0.1 < b.1.1));
        let meet = |low: (f64, f64), high: (f64, f64)| low.0.max(low.1) < high.0.min(high.1);
        let inside = meet((a.0.0, b.0.0), (a.1.0, b.1.0)) && meet((a.0.1, b.0.1), (a.1.1, b.1.1));
        let over = overlap(a, b);
        assert!(over == inside);
        kani::cover!(over & (a.0.0 < b.0.0) & (b.1.0 < a.1.0), "one box across the middle of the other");
        kani::cover!(!over & (a.1.0 == b.0.0), "boxes side by side");
    }

    /// `overlap` for **every** two boxes apart on an axis or touching at an edge (one's upper edge at or below the other's lower edge): false.
    #[kani::proof]
    fn boxes_apart_or_touching_at_an_edge_do_not_overlap() {
        let (a, b) = (any_box(), any_box());
        let apart = (a.1.0 <= b.0.0) | (b.1.0 <= a.0.0) | (a.1.1 <= b.0.1) | (b.1.1 <= a.0.1);
        kani::assume(apart);
        assert!(!overlap(a, b));
        kani::cover!((a.1.0 == b.0.0) & (a.0.1 < b.1.1) & (b.0.1 < a.1.1), "boxes touching at an edge");
    }
}
