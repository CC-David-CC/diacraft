//! The built-in stencils and their masters: seven stencils of fifty-eight original masters, thirteen more registered and filled by family (STENCIL2), and the eighteen original
//! ornaments of the Embellishments. New figures follow, and the ornaments the recipes of
//! `docs/design/decorative-sets/0.2.6/MANIFEST.md`.
//!
//! **Original figures.** Each outline is plain mathematics (a rectangle, an ellipse, a regular polygon fitted to its box, arcs through three
//! points), and its name, default size and connection points are our choice.
//! Nothing here is traced, measured or copied from another application's stencil. The flowchart names are the generic ones of the public
//! notation, read on 2026-11-01 from <https://en.wikipedia.org/wiki/Flowchart> (terminal, process, decision, input/output, predefined
//! process, on-page and off-page connectors, database, document, multiple documents, manual operation, manual input, preparation) and
//! from general descriptions of ISO 5807 flowcharts (delay, display, internal storage, summing junction, or). The drawings are ours.
//!
//! **Formulas of `Width` and `Height`**: a vertex is a share of the box, written as a formula
//! (`Width*0.809`) with the value it gives at the master's default size. An instance of another size inherits the formula and
//! evaluates it on itself, so a resize moves every vertex and every connection point with it. A share of 0
//! is a plain `0`, and a share of 1 is `Width` or `Height`. A flowchart master may also keep a slant or a rounded end the same size
//! while the box grows: `Width-Height*0.25` is a vertex a quarter of the height in from the right, at any width.
//!
//! **Fixed lengths follow the page's drop scale** (owner 2026-11-27; `docs/editing-commands.md`). A master dropped on a page whose
//! drawing scale is beyond the range of eight of its own keeps its size on paper, and a figure must look the same on paper as at 1:1, so **a length a master's formulas hold as a constant (the
//! head of a lifeline, a rounded box's corner, a package's tab, the markers of BPMN, the label bands of C4) is written times the factor the drop wrote**: `0.4*IF(DropOnPageScale>0,DropOnPageScale,1)`
//! on a shape of one piece, and `0.4*IF(Sheet.5!DropOnPageScale>0,Sheet.5!DropOnPageScale,1)` in a member of a group, which no drop writes a factor on. A cell found nowhere reads
//! 0, so the formula falls back to 1 where there is none, and a drawing whose root style has no such cell keeps the lengths it had. The one place that makes the text is `Co::formula` for the
//! coordinates of an outline and of a connection point, `scaled!` for a table of member frames, and `dress` for the margin of a container (`group_master::drop_factor` is the factor). A share of
//! the width or the height already follows the size and is written as it was, and so is anything that is no length: a ratio, an angle, a count, a text size or a line weight.
//!
//! **Connection points**: rows of the `Connection` section, `IX` 0 up, each with `X`,
//! `Y`, `DirX`, `DirY` (the way a connector leaves) and `Type` 0. Every two-dimensional master has at least four, and each lies on its outline.
//!
//! **Text block**: the seven `Text Transform` cells with the formulas a public page prints as the ones written on creation
//! So a label sits in the middle of the shape and follows its size. A Basic Flowchart master may
//! narrow the block to the part of the shape that holds text (the inside of a diamond, the body of a document).
//!
//! **Several paths**: a master of more than one `Geometry` section draws the strokes
//! that are not part of its fill (the rims of a predefined process, the front edge of a database) as sections with `NoFill` 1.
//!
//! **Stencils from files**: `opened` holds the stencils a session has opened (`stencil.open`), `bring` is the one place that decides
//! whether a document already holds a master and copies one in with the styles, colours and faces it depends on, `instance` drops an opened
//! master on a page, and `icon` looks at a master's icon. The built-in stencils above are the same kind of thing to a window: a name and a list
//! of masters. **Which built-in stencils are open** is the session's, in `opened`: all by default, the ones a template names after `file.new {template}`,
//! `stencil.open {id}` opens one more by hand and `stencil.close {id}` closes one; `shape.drop` searches every built-in stencil whether or not it is open.
//!
//! **A catalogue of registered and shipped stencils**. The stencils of the first batches ([`LEGACY_STENCILS`]) and then those each family registers (`family.rs`)
//! are every stencil the project plans, the second batch's thirteen with no masters yet. A stencil is
//! **shipped** when it has masters (`StencilSpec::shipped`): [`stencils`] gives the shipped ones in catalogue order and is the only list a command, a query or a window reads, so a stencil that is
//! not shipped is in no listing, search, `stencil.open` or `template.list` answer. A stencil is **open by default** (`StencilSpec::default_open`) in a new session: the seven of the first batches
//! are, the thirteen new ones are closed and a template opens its own.
//!
//! **A master is data** (`MasterSpec`): an outline (a polygon, an ellipse, paths, geometry made by a function, a one-dimensional figure, a group), its connection points, and optional extras
//! ([`dress::More`]): a [`dress::Dress`] (look, text, Shape Data, `User` rows, locks and role), a hidden flag and the masters it brings. A **connector master** holds its line ends, pattern and route
//! as a [`look::ConnectorLook`] on its own shape, and its instances inherit them. **A group master** (`Outline::Group`: [`group_master`]) is a `Group` with no geometry of its own and members that follow it
//! by guarded formulas (compartments as tall as their text among them); it is dropped through `instance.rs`, with every member listed, as a stencil file's group master is. **A container master** is a master whose dress has the
//! container role: a container like any other, whose outline no container command makes again.
//!
//! **What a shipped program holds**: the tables and builders of the basic set (Basic Shapes, Basic Flowchart Shapes and the hidden line ends) and
//! nothing of any other stencil. Those are descriptors made of the stencil index (`records.rs`), and their masters are read from their `.diacraft-stencil` files (`store.rs`).
//! The tables of the others, and the code that builds masters from them, compile only with the feature `stencil-tables`, which tests and the generator turn on.

// The helpers of the builders that only the tables of the feature use are unused without it; with it, and in every test build, an unused one is still reported.
#![cfg_attr(
    not(feature = "stencil-tables"),
    allow(dead_code, unused_imports, unused_macros, reason = "the tables of the stencil-tables feature use them")
)]

use std::sync::{Arc, LazyLock};

use diacraft_doc::{Cell, CellName, DocError, Document, Links, Master, Row, Section, Shape, ShapeList, ShapeType, Sheet, Value};

/// A length of a member's frame that follows the page's drop scale, as the text of a formula: `scaled!("0.08")` is `0.08*IF(Sheet.5!DropOnPageScale>0,Sheet.5!DropOnPageScale,1)`
/// (a drop beyond the range of eight writes the factor on the group, `Sheet.5`, and no member holds one). A table of frames is `&'static str`, so the
/// text is made at compile time; `group_master::drop_factor` holds the same text (a test says they are one). Only a length is written so: a share of the group's width or height is not.
macro_rules! scaled {
    ($length:literal) => {
        concat!($length, "*IF(Sheet.5!DropOnPageScale>0,Sheet.5!DropOnPageScale,1)")
    };
}

#[cfg(feature = "stencil-tables")]
mod arrows;
mod basic;
#[cfg(feature = "stencil-tables")]
mod bpmn;
mod bring;
pub mod bundled_rows;
#[cfg(feature = "stencil-tables")]
mod c4;
mod callout;
mod catalogue;
#[cfg(feature = "stencil-tables")]
mod chen;
#[cfg(feature = "stencil-tables")]
mod cloud;
mod cloud_import;
#[cfg(feature = "stencil-tables")]
mod computers;
pub(crate) mod container;
#[cfg(feature = "stencil-tables")]
mod crows_foot;
#[cfg(feature = "stencil-tables")]
mod decorative;
mod drawn;
pub(crate) mod dress;
#[cfg(feature = "stencil-tables")]
mod embellishments;
pub(crate) mod family;
#[cfg(feature = "stencil-tables")]
mod family_business_org;
#[cfg(feature = "stencil-tables")]
mod family_business_process;
#[cfg(feature = "stencil-tables")]
mod family_business_visual;
#[cfg(feature = "stencil-tables")]
mod family_cloud;
#[cfg(feature = "stencil-tables")]
mod family_drawing_aids;
#[cfg(feature = "stencil-tables")]
mod family_engineering_electrical;
#[cfg(feature = "stencil-tables")]
mod family_engineering_process;
#[cfg(feature = "stencil-tables")]
mod family_extras;
mod family_flowchart;
#[cfg(feature = "stencil-tables")]
mod family_galleries;
#[cfg(feature = "stencil-tables")]
mod family_garden;
mod family_general;
#[cfg(feature = "stencil-tables")]
mod family_icons;
#[cfg(feature = "stencil-tables")]
mod family_infographics;
#[cfg(feature = "stencil-tables")]
mod family_kubernetes;
#[cfg(feature = "stencil-tables")]
mod family_maps_building;
#[cfg(feature = "stencil-tables")]
mod family_maps_services;
#[cfg(feature = "stencil-tables")]
mod family_maps_site;
#[cfg(feature = "stencil-tables")]
mod family_network;
#[cfg(feature = "stencil-tables")]
mod family_residential;
#[cfg(feature = "stencil-tables")]
mod family_schedule;
#[cfg(feature = "stencil-tables")]
mod family_software_icons;
#[cfg(feature = "stencil-tables")]
mod family_software_notation;
#[cfg(feature = "stencil-tables")]
pub(crate) mod family_software_systems;
#[cfg(feature = "stencil-tables")]
mod family_wireframe;
#[cfg(feature = "stencil-tables")]
mod family_workflow;
#[cfg(feature = "stencil-tables")]
pub mod files;
mod flowchart;
#[cfg(feature = "stencil-tables")]
mod gane_sarson;
pub(crate) mod group_master;
pub(crate) mod hooks;
mod icon;
#[cfg(feature = "stencil-tables")]
pub(crate) mod icon_data;
pub mod index;
mod instance;
#[cfg(feature = "stencil-tables")]
mod keywords;
pub(crate) mod kit;
mod line_ends;
pub(crate) mod link_frame;
pub(crate) mod look;
mod maths;
mod meta;
mod names;
#[cfg(feature = "stencil-tables")]
mod network;
mod opened;
pub(crate) mod orgchart;
#[cfg(feature = "stencil-tables")]
mod own_frames;
mod picture;
mod pool_data;
pub mod quick;
mod records;
pub(crate) mod refs;
pub(crate) mod scale;
mod search;
pub mod store;
mod subject_words;
pub(crate) mod swimlane;
#[cfg(feature = "test-support")]
pub mod synthetic;
mod text_box;
pub mod tree;
#[cfg(feature = "stencil-tables")]
mod uml_activity;
#[cfg(feature = "stencil-tables")]
pub(crate) mod uml_class;
#[cfg(feature = "stencil-tables")]
mod uml_component;
#[cfg(feature = "stencil-tables")]
mod uml_sequence;
#[cfg(feature = "stencil-tables")]
mod uml_state;
#[cfg(feature = "stencil-tables")]
mod uml_usecase;
mod unique;
pub mod work;
pub mod xfunc;

use basic::MASTERS;

pub use bring::{Brought, Identity, MAX_BRING_NODES, Refusal, bring_master, find_same_master};
pub(crate) use bring::{bring_carried, bring_shapes, guid_key, left_out_words, used_by};
pub use callout::{CALLOUT_HEIGHT, CALLOUT_TEXT, CALLOUT_WIDTH, CalloutStyle, STYLES as CALLOUT_STYLES, find_style as find_callout_style};
pub(crate) use callout::{CalloutFrame, callout_shape, free_tip_cells, tied_tip_cells};
pub(crate) use drawn::{DrawnFrame, drawn_line_shape, drawn_shape};
#[allow(unused_imports)]
pub(crate) use family::{Alias, Built, BuiltGroup, Context, Family, Member, ShapeChange};
/// Whether a fresh drop of `spec` gives the new shape a solid fill of its own: a link of the Extras with a closed filled body or a piece of the rack's equipment.
pub(crate) fn drops_filled(spec: &MasterSpec) -> bool {
    match spec.record() {
        Some(record) => record.filled,
        None => tables_drop_filled(spec),
    }
}

/// [`drops_filled`] as the tables answer it: what the generator writes into the index. No master of the basic set is one.
#[cfg(feature = "stencil-tables")]
fn tables_drop_filled(spec: &MasterSpec) -> bool {
    family_extras::drops_filled(spec)
        || family_network::drops_filled(spec)
        || family_maps_site::drops_filled(spec)
        || family_infographics::drops_filled(spec)
}

#[cfg(not(feature = "stencil-tables"))]
fn tables_drop_filled(_: &MasterSpec) -> bool {
    false
}
#[allow(unused_imports)]
pub(crate) use meta::{ActionRow, Catalog, Points, Sizes, UserRow, UserValue, mm};
pub use meta::{Size, Units};
pub(crate) use unique::{prefix_key, renewed, unique_id_for};
// The words a family's table is written in (STENCIL2): the family modules import them from here, and a stub names none yet.
#[allow(unused_imports)]
pub(crate) use dress::{CharRow, Dress, FieldDef, FieldKind, FieldText, More, PartKind, Role, TextSpec, join_page_data};
pub use icon::{IconFormat, IconInfo, IconProblem, MAX_ICON_BYTES, decode as decode_icon, inspect as inspect_icon};
pub use instance::{MAX_LISTED_MEMBERS, OpenedDrop, drop_opened, drop_opened_following};
pub(crate) use instance::{attach_members, drop_group_master};
#[allow(unused_imports)]
pub(crate) use look::{ConnectorLook, Flag, LineEnd, Route};
pub(crate) use names::master as master_name;
pub use names::{FOLDER_NAMES, MASTER_NAMES, STENCIL_NAMES};
#[cfg(feature = "stencil-tables")]
pub use names::{master_names, stencil_names};
pub use opened::{
    AddError, Awaited, IconError, IconState, MAX_LISTED_MASTERS, MAX_OPEN_ITEMS, MAX_OPEN_MEDIA_BYTES, MAX_OPEN_STENCILS, MAX_OPEN_XML_BYTES,
    MasterEntry, ModelCost, OpenedStencil, OpenedStencils, models_parsed,
};
pub(crate) use opened::{Listing, note_model_parse};
pub(crate) use picture::picture_shape;
pub use search::{
    MAX_KEYWORD_BYTES, MAX_LISTED, MAX_QUERY_CHARS, MAX_QUERY_WORDS, MAX_SEARCHED_BYTES, MAX_SEARCHED_MASTERS, MAX_WORD_CHARS,
    Outcome as SearchOutcome, Query as SearchQuery, QueryProblem, Stop as SearchStop, answer as search_answer, search as search_stencils,
};
pub use store::MasterError;
pub use text_box::{TEXT_BOX_HEIGHT, TEXT_BOX_WIDTH, text_box_click_offset, text_box_size};
pub(crate) use text_box::{text_box_shape, text_transform_cells};
pub use tree::{Folder, MAX_FOLDER_DEPTH};

/// The `ID` of the one shape in each master's part. Shapes in master parts have an `ID` of at least 4 in
/// every sample, so ours is 5.
pub const MASTER_SHAPE_ID: u32 = 5;

/// The id and the name of the stencil.
pub const STENCIL_ID: &str = "basic";
/// The stencil's name, as the Shapes window shows it.
pub const STENCIL_NAME: &str = names::stencil("basic");
/// The id of the flowchart stencil.
pub const FLOWCHART_ID: &str = "flowchart";
/// The flowchart stencil's name, as the Shapes window shows it.
pub const FLOWCHART_NAME: &str = names::stencil("flowchart");

/// An outline or connection coordinate, written as a formula: shares of width, height and their minimum, a fixed length in inches, and a corner radius that gives way when the box is small.
///
/// The value is `w * Width + h * Height + min * MIN(Width,Height) + k + rs * MIN(rad, MIN(Width,Height) * 0.25)`. The last term is **the corner radius**: a rounded box keeps a corner of
/// `rad` inches until the box is smaller than four of them, and then the corner follows the box (`kit::rounded_box`). A coordinate holds at most one radius.
///
/// **The two lengths follow the page's drop scale**: the value is the one at the master's own scale, and the formula writes `k` and `rad` as
/// `k*<factor>` and `MIN(rad*<factor>,...)`, the factor being the `DropOnPageScale` that a drop beyond the range of eight writes (`group_master::drop_factor`), so that a fixed length is as long
/// on paper at every scale as it is on the master's. A share of the box already follows the box, and is written as it was.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Co {
    w: f64,
    h: f64,
    min: f64,
    /// A fixed length, in inches.
    k: f64,
    /// The radius of the corner term, in inches, and its coefficient: 0 for no such term.
    rad: f64,
    rs: f64,
}

/// A share `w` of `Width`.
const fn fw(w: f64) -> Co {
    Co { w, h: 0.0, min: 0.0, k: 0.0, rad: 0.0, rs: 0.0 }
}

/// A share `h` of `Height`.
const fn fh(h: f64) -> Co {
    Co { w: 0.0, h, min: 0.0, k: 0.0, rad: 0.0, rs: 0.0 }
}

/// `Width*w + Height*h`.
const fn mix(w: f64, h: f64) -> Co {
    Co { w, h, min: 0.0, k: 0.0, rad: 0.0, rs: 0.0 }
}

/// A fixed length of `k` inches.
#[allow(dead_code, reason = "the kit and the families use it as they land")]
const fn fk(k: f64) -> Co {
    Co { w: 0.0, h: 0.0, min: 0.0, k, rad: 0.0, rs: 0.0 }
}

#[allow(dead_code, reason = "the kit and the families use it as they land")]
/// `coeff` times the corner radius `rad` inches (`MIN(rad, MIN(Width,Height)*0.25)`).
const fn fr(rad: f64, coeff: f64) -> Co {
    Co { w: 0.0, h: 0.0, min: 0.0, k: 0.0, rad, rs: coeff }
}

impl Co {
    #[allow(dead_code, reason = "the kit and the families use it as they land")]
    /// The sum of two coordinates. Both may not hold a corner radius: the first one's is kept.
    const fn plus(self, o: Co) -> Co {
        let (rad, rs) = if self.rs != 0.0 { (self.rad, self.rs + if o.rad == self.rad { o.rs } else { 0.0 }) } else { (o.rad, o.rs) };
        Co { w: self.w + o.w, h: self.h + o.h, min: self.min + o.min, k: self.k + o.k, rad, rs }
    }

    /// The value at a box of `width` by `height`.
    fn value(self, width: f64, height: f64) -> f64 {
        let least = width.min(height);
        let corner = if self.rs == 0.0 { 0.0 } else { self.rs * self.rad.min(least * 0.25) };
        self.w * width + self.h * height + self.min * least + self.k + corner
    }

    /// The formula, or `None` when there is no length at all: the plain constant 0. A share of 1 is the bare name: `Width`, `Width-Height*0.5`. **A fixed length or a corner radius is written
    /// times the factor of the drop scale** (`of`): `Width-0.2*IF(DropOnPageScale>0,DropOnPageScale,1)`, `0.4*IF(...)` for a length alone.
    fn formula(self, of: Factor) -> Option<String> {
        let factor = drop_factor(of);
        let mut text = String::new();
        for (k, name) in [(self.w, "Width"), (self.h, "Height"), (self.min, "MIN(Width,Height)")] {
            if k == 0.0 {
                continue;
            }
            if text.is_empty() {
                if k < 0.0 {
                    text.push('-');
                }
            } else {
                text.push(if k < 0.0 { '-' } else { '+' });
            }
            text.push_str(name);
            if k.abs() != 1.0 {
                text.push('*');
                text.push_str(&number_text(k.abs()));
            }
        }
        if self.rs != 0.0 {
            if text.is_empty() {
                if self.rs < 0.0 {
                    text.push('-');
                }
            } else {
                text.push(if self.rs < 0.0 { '-' } else { '+' });
            }
            if self.rs.abs() != 1.0 {
                text.push_str(&number_text(self.rs.abs()));
                text.push('*');
            }
            text.push_str(&format!("MIN({}*{factor},MIN(Width,Height)*0.25)", number_text(self.rad)));
        }
        if self.k != 0.0 {
            if text.is_empty() {
                text.push_str(&number_text(self.k));
            } else {
                text.push(if self.k < 0.0 { '-' } else { '+' });
                text.push_str(&number_text(self.k.abs()));
            }
            text.push('*');
            text.push_str(factor);
        }
        (!text.is_empty()).then_some(text)
    }

    /// Whether the coordinate is a fixed length and nothing else: no share of the box and no corner radius.
    fn is_fixed(self) -> bool {
        self.w == 0.0 && self.h == 0.0 && self.min == 0.0 && self.rs == 0.0
    }

    /// The cell: a length formula with the value it gives at the default size, or the constant 0.
    fn cell(self, width: f64, height: f64, of: Factor) -> Cell {
        self.formula(of).map_or_else(|| length(self.k), |f| length_formula(&f, self.value(width, height)))
    }
}

/// A point of an outline.
type Xy = (Co, Co);

/// A connection point of a master: where it sits, and the way a connector leaves it.
#[derive(Clone, Copy, Debug)]
struct Point {
    x: Co,
    y: Co,
    dx: f64,
    dy: f64,
}

/// One piece of a path. The path starts with a `Move`, and a filled one returns to where it started.
#[derive(Clone, Copy, Debug)]
enum Seg {
    /// `MoveTo`: lifts the pen.
    Move(Co, Co),
    /// `LineTo`.
    Line(Co, Co),
    /// An arc of a circle from the pen to `to` through `via` (an `EllipticalArcTo` of ratio 1, which three points fix and which needs no sign
    /// convention for a bow).
    Arc { to: Xy, via: Xy },
    /// An arc of an ellipse whose axes are along the box's, with semi-axes `rx` and `ry`, from the pen to `to` through `via` (an
    /// `EllipticalArcTo` of ratio `rx / ry`).
    Half { to: Xy, via: Xy, rx: Co, ry: Co },
    /// A cubic Bézier with both controls and the endpoint in shares of the box.
    RelativeCubic { first: (f64, f64), second: (f64, f64), end: (f64, f64) },
    /// The ellipse that fills the box; it is the whole path.
    Ellipse,
}

/// A `Geometry` section of a master: one path.
struct PathSpec {
    /// Whether it takes the fill (`NoFill` 0). A path that only draws a stroke inside another's fill has `NoFill` 1.
    fill: bool,
    segs: &'static [Seg],
    /// `NoShow`: the path is not drawn (a marker a variant of Shape Data hides). A formula of the Shape Data, or a constant.
    no_show: Flag,
    /// `NoLine`: the path takes the fill and draws no line.
    no_line: Flag,
}

/// A `Geometry` section made by a function when the master is built ([`Outline::Code`]): the same as a [`PathSpec`], with its segments held.
struct OwnedPath {
    fill: bool,
    segs: Vec<Seg>,
    no_show: Flag,
    no_line: Flag,
}

/// The text block as shares of the box: left, bottom, width, height.
#[derive(Clone, Copy)]
struct TextBox {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

impl TextBox {
    /// The whole box.
    const FULL: TextBox = TextBox { x: 0.0, y: 0.0, w: 1.0, h: 1.0 };
}

/// The outline of a master.
#[allow(dead_code, reason = "Fixed1D, Code and Group are built by the families as they land (STENCIL2)")]
enum Outline {
    /// A real one-dimensional directed connector, constructed by the existing connector path, with its look: the Data Flow's is [`ConnectorLook::DATA_FLOW`].
    Connector(ConnectorLook),
    /// A one-dimensional shape that draws its own geometry and is **not routed**: its ends glue as a connector's do, and a move of a shape it is glued to stretches it and does not route it.
    /// The geometry is in the line's own frame: x along it, y across it.
    Fixed1D { look: ConnectorLook, paths: &'static [PathSpec] },
    /// Vertices as shares of the box, in order; the path returns to the first.
    Polygon(&'static [(f64, f64)]),
    /// The ellipse that fills the box.
    Ellipse,
    /// One or more paths, one `Geometry` section each, and where the text goes.
    Paths { paths: &'static [PathSpec], text: TextBox },
    /// Paths made by a function when the master is built, for figures with repeats. **Capped**: [`MAX_SECTIONS`] sections of [`MAX_ROWS`] rows in all ([`caps_problem`]).
    Code { build: fn() -> Vec<OwnedPath>, text: TextBox },
    /// A group of members (builds it: until then the master has its top-level shape and no members).
    Group { members: &'static [MemberSpec], text: TextBox },
    /// No outline in the program: the master is a record of the stencil index (`records.rs`), which answers what is asked of it. Its drawing is in its stencil's file.
    Record(&'static index::Master),
}

/// The most `Geometry` sections, rows and connection points one master may hold (the catalogue test holds every master to them, and a build never goes past them).
pub(crate) const MAX_SECTIONS: usize = 64;
pub(crate) const MAX_ROWS: usize = 1_024;
pub(crate) const MAX_POINTS: usize = 128;

/// One master of the stencil.
pub struct MasterSpec {
    /// A stable lowercase id, optionally namespaced (`arrows.right`). Accepted by `shape.drop`, as is the name.
    pub id: &'static str,
    pub name: &'static str,
    /// The default size in inches.
    pub width: f64,
    pub height: f64,
    /// The series and the ordinal in it, which make the GUID ([`MasterSpec::guid`]): stable, and independent of display names and catalogue order. The series is the four
    /// hexadecimal digits the GUID holds (0 to 65,535), one for each stencil. The families' tables are keyed by it. A master renewed writes another ordinal ([`MasterSpec::written_identity`]).
    identity: (u16, u16),
    outline: Outline,
    points: &'static [Point],
    /// What the master wears besides its outline: `More::NONE` for the masters of the first seven stencils.
    more: &'static More,
}

/// A stencil: a named list of masters. A family writes one with [`StencilSpec::closed`] and the words it needs more (`also`, `quick`, `members`).
#[derive(Clone, Copy)]
pub struct StencilSpec {
    /// A lowercase word: `flowchart`.
    pub id: &'static str,
    /// As the Shapes window shows it.
    pub name: &'static str,
    /// The folder of More Shapes it stands in (ours): a category of [`tree`], or a folder inside one. It names the stencil's category.
    pub folder: &'static Folder,
    /// The other folders it stands in too: the same stencil under another path, opened once.
    also: &'static [&'static Folder],
    masters: &'static [MasterSpec],
    /// Open in a new session: true for the seven stencils of the first batches, false for the new ones (a template opens its own).
    pub default_open: bool,
    /// The Quick Shapes of a drawing that set none, by master id and in order; `None` for the rule.
    quick: Option<&'static [&'static str]>,
    /// The listing of a stencil that lists masters of another; empty for a stencil that lists its own.
    pub(crate) members: &'static [Member],
}

impl StencilSpec {
    pub(crate) const fn new(
        id: &'static str,
        name: &'static str,
        folder: &'static Folder,
        masters: &'static [MasterSpec],
        default_open: bool,
    ) -> StencilSpec {
        StencilSpec { id, name, folder, also: &[], masters, default_open, quick: None, members: &[] }
    }

    /// A stencil closed in a new session.
    pub(crate) const fn closed(id: &'static str, name: &'static str, folder: &'static Folder, masters: &'static [MasterSpec]) -> StencilSpec {
        StencilSpec::new(id, name, folder, masters, false)
    }

    /// The stencil also listed under these folders.
    pub(crate) const fn also(self, folders: &'static [&'static Folder]) -> StencilSpec {
        StencilSpec { also: folders, ..self }
    }

    /// The stencil with its own default Quick Shapes: the masters of these ids, in order, at most [`quick::MAX_QUICK_PER_STENCIL`]; an empty list is a default of none.
    #[allow(
        dead_code,
        reason = "the vocabulary the families of 0.2.6 are written in: no shipped family names a default yet, and a build without tests has no other caller"
    )]
    pub(crate) const fn quick(self, ids: &'static [&'static str]) -> StencilSpec {
        StencilSpec { quick: Some(ids), ..self }
    }

    /// The stencil listing these masters, in this order: its own and those another stencil defines.
    #[allow(
        dead_code,
        reason = "the vocabulary the families of 0.2.6 are written in: no shipped stencil lists another's masters yet, and a build without tests has no other caller"
    )]
    pub(crate) const fn members(self, members: &'static [Member]) -> StencilSpec {
        StencilSpec { members, ..self }
    }

    /// The category More Shapes files it under (ours): the name of the folder at the top of [`StencilSpec::folder`], the words of the template categories
    /// (`General`, `Flowchart`) and `Software and Database`.
    pub fn category(&self) -> &'static str {
        self.folder.category().name
    }

    /// The folders More Shapes lists the stencil in besides [`StencilSpec::folder`].
    pub fn also_in(&self) -> &'static [&'static Folder] {
        self.also
    }

    /// The default Quick Shapes the stencil names, if it names them.
    pub(crate) fn default_quick(&self) -> Option<&'static [&'static str]> {
        self.quick
    }

    /// Whether a listing offers the stencil: it is shipped and lists a master a person can see. A stencil of hidden masters alone is in no list of More Shapes.
    pub fn offered(&self) -> bool {
        self.shipped() && self.listed().any(|m| !m.is_hidden())
    }

    /// The masters the stencil defines, in the order the Shapes window lists them when it lists no others ([`StencilSpec::listed`]).
    pub fn masters(&self) -> &'static [MasterSpec] {
        self.masters
    }

    /// The masters the stencil lists, in order: its own, or the members it names.
    pub fn listed(&self) -> impl ExactSizeIterator<Item = &'static MasterSpec> + Clone + use<> {
        catalogue::current().listed(self)
    }

    /// How many masters the stencil lists that a person sees.
    pub fn shown_masters(&self) -> usize {
        self.listed().filter(|m| !m.is_hidden()).count()
    }

    /// Whether the stencil has masters. One that has none is registered and not shipped: no command, query or listing reaches it.
    pub fn shipped(&self) -> bool {
        !self.masters.is_empty() || !self.members.is_empty()
    }

    /// Whether the AutoConnect strip takes masters from this stencil: every built-in one but Arrow Shapes ("Not all stencils feed it (the Arrow Shapes
    /// stencil does not)"). The rule the strip follows is `stencil/quick.rs`.
    pub fn feeds_strip(&self) -> bool {
        self.id != ARROWS_ID
    }
}

/// The id of the Arrow Shapes stencil, which does not feed the AutoConnect strip.
const ARROWS_ID: &str = "arrows";

const fn pt(fx: f64, fy: f64, dx: f64, dy: f64) -> Point {
    Point { x: fw(fx), y: fh(fy), dx, dy }
}

/// A connection point at (`x`, `y`) in the general form.
const fn pc(x: Co, y: Co, dx: f64, dy: f64) -> Point {
    Point { x, y, dx, dy }
}

use group_master::{Factor, MemberSpec, drop_factor};
use kit::SIDES;

/// The masters of Basic Shapes, in the order the Shapes window lists them. The other stencils are in [`stencils`].
pub fn masters() -> &'static [MasterSpec] {
    &MASTERS
}

/// Basic Shapes, of the basic set.
const BASIC_STENCIL: StencilSpec = StencilSpec::new(STENCIL_ID, STENCIL_NAME, &tree::GENERAL, &MASTERS, true).quick(&[
    "rectangle",
    "square",
    "circle",
    "ellipse",
    "right_triangle",
    "triangle",
    "rotated_triangle",
    "pentagon",
]);
/// Basic Flowchart Shapes, of the basic set.
const FLOWCHART_STENCIL: StencilSpec = StencilSpec::new(FLOWCHART_ID, FLOWCHART_NAME, &tree::FLOWCHART, &flowchart::FLOWCHART, true).quick(&[
    "process",
    "decision",
    "predefined_process",
    "terminator",
    "document",
    "data",
]);

/// The stencils of the first batches that a shipped program has tables of: the basic set. Every other stencil is a descriptor of the stencil index (`records.rs`).
#[cfg(not(feature = "stencil-tables"))]
static LEGACY_STENCILS: [StencilSpec; 2] = [BASIC_STENCIL, FLOWCHART_STENCIL];

/// The stencils of the first batches, in the order the Shapes window lists them: the seven open in a new session, the thirteen of the second batch (STENCIL2: UML, BPMN, C4, network,
/// cloud, crow's foot and Chen), registered with no masters and closed by default, which a family task fills, and the Embellishments, closed by default.
#[cfg(feature = "stencil-tables")]
static LEGACY_STENCILS: [StencilSpec; 21] = [
    BASIC_STENCIL,
    FLOWCHART_STENCIL,
    StencilSpec::new("decorative", names::stencil("decorative"), &tree::GENERAL, &decorative::MASTERS, true)
        .quick(&["decorative.folded-corner", "decorative.smiling-face"]),
    // The reference lists Arrow Shapes in Flowchart and in Business > Business Process.
    StencilSpec::new(ARROWS_ID, names::stencil("arrows"), &tree::FLOWCHART, &arrows::MASTERS, true)
        .also(&[&tree::BUSINESS_PROCESS])
        .quick(&["arrows.simple-double", "arrows.simple"]),
    StencilSpec::new("gane-sarson", names::stencil("gane-sarson"), &tree::SOFTWARE_SOFTWARE, &gane_sarson::MASTERS, true),
    StencilSpec::new(xfunc::ID, names::stencil("cross-functional"), &tree::FLOWCHART, &xfunc::MASTERS, true),
    // Business > Organization Chart; the first six masters above the divider, as the reference shows them.
    StencilSpec::new(orgchart::ID, orgchart::NAME, &tree::ORG_CHART, &orgchart::MASTERS, true).quick(&[
        "orgchart.executive",
        "orgchart.manager",
        "orgchart.position",
        "orgchart.assistant",
        "orgchart.consultant",
        "orgchart.vacancy",
    ]),
    // The reference's Quick Shapes.
    StencilSpec::closed("uml-class", names::stencil("uml-class"), &tree::SOFTWARE_SOFTWARE, &uml_class::MASTERS).quick(&[
        "uml-class.class",
        "uml-class.member",
        "uml-class.separator",
        "uml-class.interface",
    ]),
    StencilSpec::closed("uml-usecase", names::stencil("uml-usecase"), &tree::SOFTWARE_SOFTWARE, &uml_usecase::MASTERS)
        .quick(&["uml-usecase.actor", "uml-usecase.use-case"]),
    StencilSpec::closed("uml-sequence", names::stencil("uml-sequence"), &tree::SOFTWARE_SOFTWARE, &uml_sequence::MASTERS).quick(&[
        "uml-sequence.activation",
        "uml-sequence.lifeline",
        "uml-sequence.actor-lifeline",
        "uml-sequence.loop-fragment",
    ]),
    StencilSpec::closed("uml-activity", names::stencil("uml-activity"), &tree::SOFTWARE_SOFTWARE, &uml_activity::MASTERS).quick(&[
        "uml-activity.action",
        "uml-activity.decision",
        "uml-activity.merge-node",
        "uml-activity.initial-node",
        "uml-activity.final-node",
    ]),
    StencilSpec::closed("uml-state", names::stencil("uml-state"), &tree::SOFTWARE_SOFTWARE, &uml_state::MASTERS)
        .quick(&["uml-state.state", "uml-state.state-with-internal-behavior"]),
    StencilSpec::closed("uml-component", names::stencil("uml-component"), &tree::SOFTWARE_SOFTWARE, &uml_component::MASTERS).quick(&[
        "uml-component.component",
        "uml-component.provided-interface",
        "uml-component.required-interface",
        "uml-component.association",
    ]),
    // BPMN Shapes' Quick Shapes are the reference's.
    StencilSpec::closed("bpmn", names::stencil("bpmn"), &tree::FLOWCHART, &bpmn::MASTERS).quick(&[
        "bpmn.task",
        "bpmn.gateway",
        "bpmn.intermediate-event",
        "bpmn.end-event",
    ]),
    StencilSpec::closed("c4", names::stencil("c4"), &tree::SOFTWARE, &c4::MASTERS),
    StencilSpec::closed("network", names::stencil("network"), &tree::NETWORK, &network::MASTERS).quick(&[
        "network.wireless-access-point",
        "network.ring-network",
        "network.ethernet",
        "network.server",
        "network.mainframe",
        "network.router",
        "network.switch",
        "network.firewall",
    ]),
    StencilSpec::closed("computers", names::stencil("computers"), &tree::NETWORK, &computers::MASTERS).quick(&[
        "computers.pc",
        "computers.virtual-pc",
        "computers.terminal",
        "computers.wdm",
    ]),
    StencilSpec::closed("cloud", names::stencil("cloud"), &tree::NETWORK, &cloud::MASTERS),
    // The Quick Shapes are not observed; Entity and Relationship stay first.
    StencilSpec::closed("crows-foot", names::stencil("crows-foot"), &tree::DATABASE, &crows_foot::MASTERS)
        .quick(&["crows-foot.entity", "crows-foot.relationship"]),
    StencilSpec::closed("chen", names::stencil("chen"), &tree::DATABASE, &chen::MASTERS).quick(&["chen.entity", "chen.weak-entity"]),
    StencilSpec::closed("embellishments", names::stencil("embellishments"), &tree::GENERAL, &embellishments::MASTERS).quick(embellishments::QUICK),
];

/// **Every stencil the project registers**, in the order the Shapes window lists them: the stencils of the first batches ([`LEGACY_STENCILS`]) and then each family's (`family::FAMILIES`).
/// A stencil with no masters is not shipped ([`StencilSpec::shipped`]): nothing reads it but [`registered`], which the catalogue's own tests use.
static ALL_STENCILS: LazyLock<Vec<StencilSpec>> =
    LazyLock::new(|| LEGACY_STENCILS.iter().chain(family::FAMILIES.iter().flat_map(|f| f.stencils.iter())).copied().collect());

/// The stencils among `all` that are shipped, in the order given.
fn shipped_among(all: &[StencilSpec]) -> Vec<StencilSpec> {
    all.iter().filter(|s| s.shipped()).copied().collect()
}

/// The ids among `all` of the stencils a new session has open: the shipped ones that are open by default, in the order given.
fn default_open_among(all: &[StencilSpec]) -> Vec<&'static str> {
    all.iter().filter(|s| s.shipped() && s.default_open).map(|s| s.id).collect()
}

/// Every registered stencil, shipped or not, in catalogue order: for the catalogue's own tests, which hold the registration to its rules before a family fills it.
#[cfg(test)]
pub(crate) fn registered() -> &'static [StencilSpec] {
    &ALL_STENCILS
}

/// The built-in stencils that are shipped, in the order the Shapes window lists them. **The one list a command, a query or a window reads** (`catalogue`).
pub fn stencils() -> &'static [StencilSpec] {
    catalogue::current().stencils()
}

/// The stencils among [`ALL_STENCILS`] that are shipped: the filter is made once.
fn shipped_stencils() -> &'static [StencilSpec] {
    static SHIPPED: LazyLock<Vec<StencilSpec>> = LazyLock::new(|| shipped_among(&ALL_STENCILS));
    SHIPPED.as_slice()
}

/// The ids of the stencils a new session has open, in catalogue order: the shipped ones that are open by default.
pub(crate) fn default_open_ids() -> Vec<&'static str> {
    default_open_among(stencils())
}

/// Every master of every shipped stencil. A hidden master (the custom line ends) is in no stencil and so is not here ([`find_any`] finds it).
pub fn all_masters() -> impl Iterator<Item = &'static MasterSpec> {
    catalogue::current().masters()
}

/// What the table of the built-in masters' `BaseID`s holds of each: the shipped stencil that holds the master (none for a hidden master, a line end), and the master.
type GuidEntry = (Option<&'static str>, &'static MasterSpec);

/// The built-in masters' `BaseID`s (every identity a drawing may hold the master by, [`MasterSpec::identities`], in capitals), each with what [`GuidEntry`] says. One table of the shipped
/// catalogue, made once.
fn guid_table() -> &'static std::collections::HashMap<String, GuidEntry> {
    static TABLE: LazyLock<std::collections::HashMap<String, GuidEntry>> = LazyLock::new(|| {
        let mut table = std::collections::HashMap::new();
        // The first stencil that holds a master names it, which is the stencil it is in when it is in one only.
        catalogue::shipped().each_identity(|guid, stencil, master| {
            table.entry(guid).or_insert((Some(stencil), master));
        });
        for master in line_ends::MASTERS.iter() {
            for guid in master.identities() {
                table.entry(guid.to_ascii_uppercase()).or_insert((None, master));
            }
        }
        table
    });
    &TABLE
}

/// The id of the shipped built-in stencil that holds the master whose identity is `guid` (`MasterSpec::identities`, compared whole, in any case, with white space round it), if one does: what a drawing's masters say about the stencils they came from. A master that is in no stencil
/// (the hidden line ends) is none's. One table, made once (`catalogue`).
pub(crate) fn stencil_of_guid(guid: &str) -> Option<&'static str> {
    by_guid(guid).map(|(stencil, _)| stencil)
}

/// The id of the built-in master whose identity is `guid`, as [`stencil_of_guid`] compares it: what a master of a drawing is, whatever `UniqueID` the drawing gave it.
pub(crate) fn builtin_master_id(guid: &str) -> Option<&'static str> {
    by_guid(guid).map(|(_, spec)| spec.id)
}

/// The shipped stencil and its master that `guid` names, as [`stencil_of_guid`] compares it.
fn by_guid(guid: &str) -> Option<(&'static str, &'static MasterSpec)> {
    // No built-in guid is longer than 38 characters (`{D1AC0001-0000-4000-8000-000000000001}`): a longer text is none of them and is not copied.
    if guid.len() > 64 {
        return None;
    }
    catalogue::current().by_identity(&guid.trim().to_ascii_uppercase())
}

/// Whether `guid` is the `BaseID` of a built-in master, shipped or hidden (compared as [`stencil_of_guid`] does): a master that holds one is a built-in master of some build, whatever `UniqueID`
/// that build gave it, and a copy of it in another drawing is the same master by it alone.
pub(crate) fn is_builtin_guid(guid: &str) -> bool {
    guid.len() <= 64 && guid_table().contains_key(&guid.trim().to_ascii_uppercase())
}

/// A built-in master by its exact id, shipped or hidden: what [`More::brings`] names.
pub(crate) fn find_any(id: &str) -> Option<&'static MasterSpec> {
    catalogue::current().find_exact(id)
}

/// What `stencil.list` answers about the built-in stencils: `{stencils: [{id, name, builtin: true, masters: [{id, name, width, height,
/// connection_points}]}]}`, the sizes in inches. The stencils a session has opened come after them: [`list_with`].
pub fn list() -> serde_json::Value {
    list_with(&OpenedStencils::new())
}

/// What `stencil.list` answers: the built-in stencils that are open (a new session has the seven of the first batches, a template names the ones it opens) and then the stencils the session
/// has opened from files, each as [`OpenedStencil::to_json`] has it (`builtin: false`), and `available`, the built-in stencils that are offered and not open (`{id, name, builtin: true, category,
/// category_path, masters_total}`: the masters a person sees), which `stencil.open {id}` opens. A stencil that is not shipped, or that holds no master to see, is not in `available` ([`StencilSpec::offered`]). Each built-in
/// stencil names its `category` and `category_path`, the folders from the category down to the one it stands in; a stencil file names neither.
pub fn list_with(opened: &OpenedStencils) -> serde_json::Value {
    let open = opened.open_builtins();
    let mut stencils: Vec<serde_json::Value> = open
        .iter()
        .filter_map(|id| match builtin_stencil(id) {
            Some(s) => Some(open_builtin_json(s)),
            // A bundled stencil is listed as built in, in the place it was opened in.
            None => opened.bundled_open(id).map(|s| s.to_json()),
        })
        .collect();
    stencils.extend(opened.iter().filter(|s| s.bundled().is_none()).map(|s| s.to_json()));
    let mut available: Vec<serde_json::Value> = stencils_not_in(open)
        .filter(|s| s.offered())
        .map(|s| {
            let mut entry = builtin_json(s);
            if let Some(map) = entry.as_object_mut() {
                map.insert("masters_total".to_owned(), serde_json::json!(s.shown_masters()));
            }
            entry
        })
        .collect();
    available.extend(bundled_rows::rows().iter().filter(|row| opened.bundled_open(row.id).is_none()).map(|row| {
        let mut entry = bundled_rows::listing_json(row);
        if let Some(map) = entry.as_object_mut() {
            map.insert("masters_total".to_owned(), serde_json::json!(row.masters));
        }
        entry
    }));
    serde_json::json!({ "stencils": stencils, "available": available })
}

/// An open built-in stencil as `stencil.list` answers it, with its masters.
fn open_builtin_json(s: &StencilSpec) -> serde_json::Value {
    let masters: Vec<serde_json::Value> = s.listed().inspect(|_| work::examined()).filter(|m| !m.is_hidden()).map(|m| master_json_in(s, m)).collect();
    // A hidden pattern master is no shape to drop: the fill and line pattern lists offer it while its stencil is open.
    let patterns: Vec<serde_json::Value> = s.listed().filter(|m| m.is_pattern_only()).map(|m| master_json_in(s, m)).collect();
    let mut entry = builtin_json(s);
    if let Some(map) = entry.as_object_mut() {
        map.insert("masters".to_owned(), serde_json::Value::Array(masters));
        if !patterns.is_empty() {
            map.insert("patterns".to_owned(), serde_json::Value::Array(patterns));
        }
        // An open stencil is listed with no folder.
        map.insert("name".to_owned(), serde_json::json!(title_in_list(s)));
    }
    entry
}

/// The title a list that shows no folder gives a built-in stencil (the open stencils of `stencil.list`, the groups of a search):
/// its own, and where another shipped stencil has the same title, the name of the folder it stands in, in brackets after it (Common Icons (Software) and Common
/// Icons (Wireframe)). The More Shapes menu shows the folders and keeps the title as it is.
pub(crate) fn title_in_list(s: &StencilSpec) -> String {
    if stencils().iter().any(|other| other.id != s.id && other.name == s.name) {
        format!("{} ({})", s.name, s.folder.name)
    } else {
        s.name.to_owned()
    }
}

/// What a listing says of a built-in stencil whether or not it is open: `{id, name, builtin: true, category, category_path}`, and `also_paths`, the paths of the other folders it is listed in
/// Where it has some.
fn builtin_json(s: &StencilSpec) -> serde_json::Value {
    let mut value =
        serde_json::json!({ "id": s.id, "name": s.name, "builtin": true, "category": s.category(), "category_path": tree::path_json(s.folder) });
    if let (false, Some(map)) = (s.also_in().is_empty(), value.as_object_mut()) {
        map.insert("also_paths".to_owned(), s.also_in().iter().map(|f| tree::path_json(f)).collect());
    }
    value
}

/// Makes the entry `value` of a built-in master, as `stencil.list`, `stencil.quick` and `stencil.search` list one, say the size a drop on a page of `units` has: only a master
/// with a US and a metric size changes, which its entry says (`variants`, both sizes: [`master_json`]), so that sizing a list looks no master up.
pub(crate) fn size_for(value: &mut serde_json::Value, units: Units) {
    let Some(map) = value.as_object_mut() else { return };
    let Some(size) = map.get("variants").and_then(|v| v.get(units.word())) else { return };
    let (Some(width), Some(height)) = (size.get("width").cloned(), size.get("height").cloned()) else { return };
    map.insert("width".into(), width);
    map.insert("height".into(), height);
    map.insert("units".into(), serde_json::json!(units.word()));
}

/// [`master_json`] for the listing of `stencil`: a member with something that differs there says `member_of` (the stencil a drop must name, so that the drop is this stencil's) and that stencil's
/// observed sizes.
fn master_json_in(stencil: &StencilSpec, m: &MasterSpec) -> serde_json::Value {
    let mut value = master_json(m);
    if stencil.members.is_empty() {
        return value;
    }
    let membership = catalogue::current().membership(stencil.id, m.id);
    if let (Some(membership), Some(map)) = (membership, value.as_object_mut()) {
        map.insert("member_of".to_owned(), serde_json::json!(stencil.id));
        if let Some(observed) = membership.sizes.and_then(observed_json) {
            map.insert("observed".to_owned(), observed);
        }
    }
    value
}

/// The sizes a source gives that make no variant: `{us?: {width, height}, metric?: {..}}`; `None` for none and for variants, which a listing says as `variants`.
fn observed_json(sizes: Sizes) -> Option<serde_json::Value> {
    let Sizes::Observed { us, metric } = sizes else { return None };
    let size = |s: Size| serde_json::json!({ "width": s.width, "height": s.height });
    let mut map = serde_json::Map::new();
    for (word, held) in [(Units::Us.word(), us), (Units::Metric.word(), metric)] {
        if let Some(held) = held {
            map.insert(word.to_owned(), size(held));
        }
    }
    (!map.is_empty()).then_some(serde_json::Value::Object(map))
}

/// A built-in master as `stencil.list` and `stencil.search` list it: `{id, name, width, height, connection_points}`; `one_d` for a connector or a one-dimensional figure, with `ends:
/// {begin, end, pattern}` (the line-end numbers and the pattern its cells resolve to: the window draws a tile from them); `part` for one whose drop is put in a structure (a Swimlane, a
/// Separator), `report` (the report's id) for a report master, and `autoconnect: false` for one that is no connector and that the AutoConnect strip never offers (a part, or a master of a stencil that does not feed the strip).
fn master_json(m: &MasterSpec) -> serde_json::Value {
    work::entry();
    // A master of a stencil the scale table holds is listed at the size a drop makes, in drawing units; every other at its own, as before.
    let (width, height) = if m.is_scaled() { m.size_in(Units::Us) } else { (m.width, m.height) };
    let mut value = serde_json::json!({ "id": m.id, "name": m.name, "width": width, "height": height, "connection_points": m.point_count() });
    if let Some(map) = value.as_object_mut() {
        if m.has_unit_sizes() {
            let size = |units| {
                let (width, height) = m.size_in(units);
                serde_json::json!({ "width": width, "height": height })
            };
            // The master's own size is the US one; a listing for a metric page rewrites it (`size_for`).
            map.insert("units".into(), serde_json::json!(Units::Us.word()));
            map.insert("variants".into(), serde_json::json!({ "us": size(Units::Us), "metric": size(Units::Metric) }));
        }
        if let Some(observed) = m.observed_sizes().and_then(observed_json) {
            map.insert("observed".into(), observed);
        }
        if m.is_connector() {
            map.insert("one_d".into(), serde_json::json!(true));
        }
        if let Some((begin, end, pattern)) = m.ends() {
            map.insert("ends".into(), serde_json::json!({ "begin": begin, "end": end, "pattern": pattern }));
        }
        if m.is_part() {
            map.insert("part".into(), serde_json::json!(true));
        }
        // A report master's drop runs its report and places no shape of its own: the window draws its tile from its figure and never runs the report.
        if let Some(report) = m.report() {
            map.insert("report".into(), serde_json::json!(report.id));
        }
        // A master whose drop places a group a rule builds: its tile too is drawn from its own figure.
        if let Some(built) = m.built() {
            map.insert("built".into(), serde_json::json!(built));
        }
        // A pattern master says what it patterns, so that a window lists it without building it.
        if let Some(pattern) = m.pattern() {
            map.insert("pattern".into(), serde_json::json!(pattern.word()));
        }
        if !m.is_connector() && !m.on_strip() {
            map.insert("autoconnect".into(), serde_json::json!(false));
        }
    }
    value
}

/// The shipped built-in stencils whose id is not in `open`, in the order of the catalogue.
fn stencils_not_in<'a>(open: &'a [&'static str]) -> impl Iterator<Item = &'static StencilSpec> + 'a {
    stencils().iter().filter(move |s| !open.contains(&s.id))
}

impl MasterSpec {
    /// The record of the stencil index the descriptor is made of, for a master the program holds no table of.
    fn record(&self) -> Option<&'static index::Master> {
        match self.outline {
            Outline::Record(record) => Some(record),
            _ => None,
        }
    }

    /// Whether the master's stencil holds it at a drawing scale (`scale.rs`), so that a listing says its size in drawing units.
    fn is_scaled(&self) -> bool {
        match self.record() {
            Some(record) => record.scaled,
            None => scale::of(self, Units::Us).is_some(),
        }
    }

    /// The sizes a source gives that make no variant of the master, where it holds some.
    fn observed_sizes(&self) -> Option<Sizes> {
        match self.record() {
            Some(record) => records::observed(record.observed_us, record.observed_metric),
            None => {
                self.catalog().map(|c| c.sizes).filter(|sizes| matches!(sizes, Sizes::Observed { us, metric } if us.is_some() || metric.is_some()))
            }
        }
    }

    /// The line-end numbers and the pattern of a one-dimensional master.
    fn ends(&self) -> Option<(u8, u8, u8)> {
        match self.record() {
            Some(record) => record.ends,
            None => self.look().map(|look| look.numbers()),
        }
    }

    /// The connection points this master has.
    pub fn point_count(&self) -> usize {
        match self.record() {
            Some(record) => record.points.len(),
            None => self.points.len(),
        }
    }

    /// The `BaseID` of this master: fixed, so a drawing that already holds the master is found again (a copy keeps its `BaseID`). The `UniqueID` is another
    /// ([`MasterSpec::unique_id`]). Ours: no spec gives a form.
    /// `{D1AC<series as four hex digits>-0000-4000-8000-<ordinal as twelve>}`: Basic Shapes are `D1AC0001`, Basic
    /// Flowchart `D1AC0002`, each numbered from 1, and the second batch's stencils series 9 to 21 and the hidden line ends 22. A series past 255 is spelt the same way (`D1AC0100` for 256,
    /// up to `D1ACFFFF` for 65,535). A master with a US and a metric size has a `BaseID` for each ([`MasterSpec::guid_for`]).
    /// The ordinal is the one the master writes: for the masters `meta::renewed` lists (the 119, the 21 of and those 0.2.7 changed) it is not the one the descriptor
    /// declares ([`MasterSpec::written_identity`]).
    pub(crate) fn guid(&self) -> String {
        let (series, at) = self.written_identity();
        meta::guid_text(series, 0, at)
    }

    /// Where this master's connection points are, from the lower left corner of its box at its default size: `(x, y)` in inches, in the order of the `Connection` section
    /// (`IX` 0 up). A shape dropped from the master has them there, whatever its place on the page (`shape.drop` gives it the master's size). What the window's drop
    /// preview passes the snap as the new shape's own places ([`crate::snap::dropped_points`]).
    pub fn connection_offsets(&self) -> Vec<(f64, f64)> {
        self.connection_offsets_at(self.width, self.height)
    }

    /// [`MasterSpec::connection_offsets`] for a box of `width` by `height`: the places that follow the size (shares of it) move with it, a fixed distance does not. A drop beyond the
    /// range of eight of the page's drawing scale has the master's size times the ratio.
    pub fn connection_offsets_at(&self, width: f64, height: f64) -> Vec<(f64, f64)> {
        match self.record() {
            Some(record) => {
                let value = |[w, h, min, k, rad, rs]: index::Coordinate| Co { w, h, min, k, rad, rs }.value(width, height);
                record.points.iter().map(|[x, y]| (value(*x), value(*y))).collect()
            }
            None => self.points.iter().map(|p| (p.x.value(width, height), p.y.value(width, height))).collect(),
        }
    }

    /// Whether the master is one-dimensional: a connector, or a figure that is drawn along a line (`Fixed1D`). Its ends glue and it has a width and no height; the AutoConnect strip never
    /// offers it, and it needs no connection point of its own.
    pub fn is_connector(&self) -> bool {
        match self.outline {
            Outline::Record(record) => record.connector,
            _ => matches!(self.outline, Outline::Connector(_) | Outline::Fixed1D { .. }),
        }
    }

    /// Whether the master is a one-dimensional figure that is **not routed** (`Fixed1D`): its geometry is its own and a move of a shape it is glued to stretches it.
    pub fn is_fixed_1d(&self) -> bool {
        match self.outline {
            Outline::Record(record) => record.fixed_1d,
            _ => matches!(self.outline, Outline::Fixed1D { .. }),
        }
    }

    /// The line ends, pattern and route of a one-dimensional master.
    fn look(&self) -> Option<&ConnectorLook> {
        match &self.outline {
            Outline::Connector(look) | Outline::Fixed1D { look, .. } => Some(look),
            _ => None,
        }
    }

    /// Whether the window and the listing leave the master out (a hidden line end).
    pub fn is_hidden(&self) -> bool {
        match self.record() {
            Some(record) => record.hidden,
            None => self.more.hidden,
        }
    }

    /// The dress of the master, when it has one.
    fn dress(&self) -> Option<&'static Dress> {
        self.more.dress
    }

    /// Whether a drop of this master is put in a structure and is no shape of its outline: a Swimlane is inserted in a list of lanes, a Separator splits a phase (`xfunc.rs`), and BPMN's Pool
    /// and Lane are parts too (their dress says so).
    pub fn is_part(&self) -> bool {
        match self.record() {
            Some(record) => record.part,
            None => xfunc::is_part(self.id) || self.dress().is_some_and(|d| matches!(d.role, Role::Part(_))),
        }
    }

    /// Whether the master is a container (the container role of its dress: a package, a subject): a shape dropped inside it joins it, and the AutoConnect strip passes over it.
    pub fn is_container(&self) -> bool {
        match self.record() {
            Some(record) => record.container,
            None => self.dress().is_some_and(|d| matches!(d.role, Role::Container { .. })),
        }
    }

    /// Whether a drop of this master on a bare page is no one shape of the master: it makes a structure of several shapes (BPMN's Pool: a frame, a list of lanes and a lane; a Swimlane of the
    /// Cross-Functional Flowchart: its frame, lists, lane and phase) or is refused (a Separator, which only splits a phase). The checks that drop a master and look at the one shape it makes
    /// pass it over, and its own tests look at the structure.
    pub fn makes_structure(&self) -> bool {
        match self.record() {
            Some(record) => record.structure,
            None => self.part_kind() == Some(PartKind::Pool) || xfunc::is_part(self.id),
        }
    }

    /// What part of a structure the master is, when its drop is put in one: BPMN's Pool and Lane (their dress says so). The Swimlane and the Separator of the Cross-Functional Flowchart stencil are
    /// parts by their ids (`xfunc::is_part`) and say none here.
    pub(crate) fn part_kind(&self) -> Option<PartKind> {
        hooks::part_kind(self)
    }

    /// Whether the AutoConnect strip may offer this master: it is no connector, no part of a structure, no container, **no shape that no connector joins** (a title or a key: the strip adds
    /// a shape and joins it to the one it came from), and in a stencil that feeds the strip.
    pub fn on_strip(&self) -> bool {
        if let Some(record) = self.record() {
            return record.strip;
        }
        !self.is_connector()
            && !self.is_part()
            && !self.is_container()
            && !self.dress().is_some_and(|d| matches!(d.role, Role::Pointless))
            && stencils().iter().filter(|s| !s.feeds_strip()).all(|s| s.masters.iter().all(|m| m.id != self.id))
    }

    /// Where the text goes.
    fn text_box(&self) -> TextBox {
        self.outline.text_box()
    }

    /// Whether the master is a group of members (a class's compartments, a lifeline's head and stem): dropped as a group with its members listed (`group_master`).
    pub fn is_group(&self) -> bool {
        match self.outline {
            Outline::Record(record) => record.group,
            _ => matches!(self.outline, Outline::Group { .. }),
        }
    }
}

/// The built-in master the shape `id` of `page` is an instance of, by the identity of the drawing's master (`BaseID`, else `UniqueID`): the shape's own `Master` only, so a
/// member of a group master's instance has none. `None` for any other shape, and for a shape that is not there.
pub(crate) fn builtin_of_shape(doc: &diacraft_doc::Document, page: u32, id: u32) -> Option<&'static MasterSpec> {
    let at = doc.find_shape(diacraft_doc::Owner::Page(page), id)?;
    builtin_of_master(doc.master(doc.shape(&at)?.master?)?)
}

/// The built-in master a drawing's master stands for: the one whose identity it holds (`BaseID`, else `UniqueID`), else, for a master another program made,
/// the generic cloud master its name is an import key of (`cloud_import`: read only here, when a drawing's master is looked at).
pub(crate) fn builtin_of_master(master: &diacraft_doc::Master) -> Option<&'static MasterSpec> {
    let by_identity = master.raw.get("BaseID").or(master.unique_id.as_deref()).and_then(by_guid).map(|(_, spec)| spec);
    by_identity.or_else(|| cloud_import::master_of(master))
}

/// The built-in stencil a drawing's master that is no copy of a built-in one opens: the stencil of the generic cloud master its name is an import key of
/// `None` for any other name.
pub(crate) fn stencil_of_imported(master: &diacraft_doc::Master) -> Option<&'static str> {
    cloud_import::master_of(master).and_then(|spec| stencil_of_guid(&spec.guid_for(Units::Us)))
}

impl MasterSpec {
    /// The writes the master makes of a drag of its control row `row` on the page shape `id` by `delta` (the distance asked, in the shape's own frame, in
    /// inches, not held to the row's axes), as one `sheet.set_cells` request (`{writes: [{page, id, cell, formula, force?}]}`); `None` leaves the drag to the generic rule
    /// of `draw::controls`. **The one place a stencil family gives a master a construction of its own**: a family adds its master here, and the window's
    /// gesture and `shape.move_control` reach it unchanged. Silt Chain's Length is the one so far.
    pub fn control_drag_writes(&self, doc: &diacraft_doc::Document, page: u32, id: u32, row: &str, delta: (f64, f64)) -> Option<serde_json::Value> {
        hooks::control_drag_writes(self, doc, page, id, row, delta)
    }
}

/// The master a person or a program means by `key`, in any built-in stencil: its id or its name, in any case, with spaces, hyphens and
/// underscores alike, or an alias. IDs are unique; repeated display names select the first (legacy) master. A key longer than [`quick::MAX_KEY_BYTES`] bytes names none.
pub fn find_master(key: &str) -> Option<&'static MasterSpec> {
    if key.len() > quick::MAX_KEY_BYTES {
        return None;
    }
    catalogue::current().find(&catalogue::simple(key))
}

/// The shipped built-in stencil with this exact id (a stencil that is registered and has no masters is no stencil to any caller).
pub fn builtin_stencil(id: &str) -> Option<&'static StencilSpec> {
    catalogue::current().stencil(id)
}

/// The shipped built-in stencil a person or a program means by `key`: its id, in any case, with white space round it, else a title a family keeps for one. A key longer
/// than [`quick::MAX_KEY_BYTES`] bytes is not looked at.
pub fn find_stencil(key: &str) -> Option<&'static StencilSpec> {
    if key.len() > quick::MAX_KEY_BYTES {
        return None;
    }
    let wanted = key.trim().to_ascii_lowercase();
    stencils().iter().find(|s| s.id == wanted).or_else(|| catalogue::current().titled(key))
}

/// The shipped built-in stencil a command's `stencil` parameter names: its exact id, else a title a family keeps for one.
pub(crate) fn named_stencil(key: &str) -> Option<&'static StencilSpec> {
    builtin_stencil(key).or_else(|| if key.len() > quick::MAX_KEY_BYTES { None } else { catalogue::current().titled(key) })
}

/// The id of the stencil a template's or a drawing's list names by `key`: a shipped built-in stencil's or a bundled one's. A name is never a path.
pub(crate) fn listed_id(key: &str) -> Option<&'static str> {
    find_stencil(key).map(|s| s.id).or_else(|| bundled_rows::find(key).map(|row| row.id))
}

/// The master a person or a program means by `key` in one built-in stencil: as [`find_master`], but only what that stencil lists is looked at, and the aliases held in it.
pub fn find_master_in(stencil: &StencilSpec, key: &str) -> Option<&'static MasterSpec> {
    if key.len() > quick::MAX_KEY_BYTES {
        return None;
    }
    // One stencil is walked, and no string is made for a descriptor it passes.
    catalogue::current().find_in(stencil, &catalogue::simple(key))
}

/// A number as the text of a value: rounded to nine places, so that arithmetic noise (`0.30000000000000004`) is not kept. **A zero is `0`, whichever way it came**: a negative zero
/// (`-0.0`, or a number a hair below 0 that the rounding takes to it, which is what a point of a route carried into a connector's own frame and out again is) is no `-0` in a cell,
/// where it would be noise in a file, and the difference between two writes of one route that is none.
pub fn number_text(n: f64) -> String {
    let rounded = (n * 1.0e9).round() / 1.0e9;
    let rounded = if rounded.is_finite() && rounded != 0.0 { rounded } else { 0.0 };
    Value::from_number(rounded).map_or_else(|| "0".to_owned(), |v| v.text().to_owned())
}

/// A length constant, in inches.
fn length(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n))).with_unit("IN")
}

/// A plain number constant.
fn plain(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n)))
}

/// A length formula with the value it gives.
fn length_formula(formula: &str, n: f64) -> Cell {
    Cell::with_formula(formula, Some(Value::from_text(&number_text(n)))).with_unit("IN")
}

/// A share of `of` (`Width` or `Height`), as a cell: `Width*0.5` with its value at `size`, `Width` for 1, and the constant 0 for 0.
fn share(of: &str, f: f64, size: f64) -> Cell {
    if f == 0.0 {
        length(0.0)
    } else if f == 1.0 {
        length_formula(of, size)
    } else {
        length_formula(&format!("{of}*{}", number_text(f)), f * size)
    }
}

fn put(cells: &mut std::collections::BTreeMap<CellName, Cell>, name: &str, cell: Cell) {
    cells.insert(CellName::new(name), cell);
}

/// A row of a section keyed by `IX`.
fn row(ix: u32, row_type: Option<&str>, cells: Vec<(&str, Cell)>) -> Arc<Row> {
    let mut row = Row { ix: Some(ix), row_type: row_type.map(Arc::from), ..Row::default() };
    for (name, cell) in cells {
        put(&mut row.cells, name, cell);
    }
    Arc::new(row)
}

/// A row of a text section (`Character`, `Paragraph`) keyed by `IX`, holding `cells`; **a row past the first is whole**: it holds every cell
/// `diacraft_doc::root_text::row_cells` names for its section, those `cells` leaves out with the value the renderer assumes. A style holds row 0 alone, so a reader of the file takes nothing for a
/// cell such a row lacks from anywhere else, and reads it as 0: a `FontScale` of 0 piles the letters of a run on one another. Row 0 leans on the
/// styles, as the rows of files do.
fn text_row(section: &str, ix: u32, cells: Vec<(&str, Cell)>) -> Arc<Row> {
    let mut made = row(ix, None, cells);
    if ix >= 1 {
        diacraft_doc::root_text::complete_row_cells(section, &mut Arc::make_mut(&mut made).cells);
    }
    made
}

/// A `Geometry` section with its five flags: `NoFill` is 1 for a path that only strokes, and the others are 0.
fn flagged_section(ix: u32, fill: bool) -> Section {
    let mut section = Section::new("Geometry", Some(ix));
    for flag in ["NoFill", "NoLine", "NoShow", "NoSnap", "NoQuickDrag"] {
        put(&mut section.cells, flag, plain(if flag == "NoFill" && !fill { 1.0 } else { 0.0 }));
    }
    section
}

/// The row of an ellipse that fills the box: the centre, a point on the right and a point on top.
fn ellipse_row(ix: u32, w: f64, h: f64) -> Arc<Row> {
    row(
        ix,
        Some("Ellipse"),
        vec![
            ("X", share("Width", 0.5, w)),
            ("Y", share("Height", 0.5, h)),
            ("A", share("Width", 1.0, w)),
            ("B", share("Height", 0.5, h)),
            ("C", share("Width", 0.5, w)),
            ("D", share("Height", 1.0, h)),
        ],
    )
}

/// The ratio `D` of an elliptical arc whose semi-axes are `rx` along the box's x and `ry` along its y (`D` is the length of the
/// axis the angle `C` points along over the other's). A formula of the two, so that the arc stays a half-ellipse as the box is resized.
fn ratio_cell(rx: Co, ry: Co, w: f64, h: f64, of: Factor) -> Cell {
    let (a, b) = (rx.value(w, h), ry.value(w, h));
    let value = if b == 0.0 { 1.0 } else { a / b };
    // Two fixed lengths are in a ratio that the factor of the drop scale leaves as it is: a plain number.
    if rx.is_fixed() && ry.is_fixed() {
        return plain(value);
    }
    match (rx.formula(of), ry.formula(of)) {
        (Some(top), Some(bottom)) => Cell::with_formula(&format!("({top})/({bottom})"), Some(Value::from_text(&number_text(value)))),
        _ => plain(value),
    }
}

/// The row of a segment. The axis angle `C` of an arc is 0 (the box's x axis); its ratio `D` is 1 for a circle. A fixed length in it follows the drop scale through the factor `of` reads.
fn seg_row(ix: u32, seg: &Seg, w: f64, h: f64, of: Factor) -> Arc<Row> {
    let at = |x: &Co, y: &Co| [("X", x.cell(w, h, of)), ("Y", y.cell(w, h, of))];
    let arc = |kind: &str, to: &Xy, via: &Xy, ratio: Cell| {
        let [x, y] = at(&to.0, &to.1);
        row(ix, Some(kind), vec![x, y, ("A", via.0.cell(w, h, of)), ("B", via.1.cell(w, h, of)), ("C", plain(0.0)), ("D", ratio)])
    };
    match seg {
        Seg::Move(x, y) => row(ix, Some("MoveTo"), at(x, y).into()),
        Seg::Line(x, y) => row(ix, Some("LineTo"), at(x, y).into()),
        Seg::Arc { to, via } => arc("EllipticalArcTo", to, via, plain(1.0)),
        Seg::Half { to, via, rx, ry } => arc("EllipticalArcTo", to, via, ratio_cell(*rx, *ry, w, h, of)),
        Seg::RelativeCubic { first, second, end } => row(
            ix,
            Some("RelCubBezTo"),
            vec![
                ("X", plain(end.0)),
                ("Y", plain(end.1)),
                ("A", plain(first.0)),
                ("B", plain(first.1)),
                ("C", plain(second.0)),
                ("D", plain(second.1)),
            ],
        ),
        Seg::Ellipse => ellipse_row(ix, w, h),
    }
}

/// One `Geometry` section from a path: `IX` `ix`, the flags it says, and its rows (at most `rows_left`, the rest of the master's [`MAX_ROWS`]). → the section.
fn path_section(ix: u32, path: (bool, &[Seg], &Flag, &Flag), (w, h): (f64, f64), of: Factor, rows_left: &mut usize) -> Section {
    let (fill, segs, no_show, no_line) = path;
    let mut section = flagged_section(ix, fill);
    if !matches!(no_show, Flag::Off) {
        put(&mut section.cells, "NoShow", no_show.cell());
    }
    if !matches!(no_line, Flag::Off) {
        put(&mut section.cells, "NoLine", no_line.cell());
    }
    for (i, seg) in segs.iter().enumerate() {
        if *rows_left == 0 {
            break;
        }
        *rows_left -= 1;
        section.rows.push(seg_row(u32::try_from(i + 1).unwrap_or(u32::MAX), seg, w, h, of));
    }
    section
}

/// The sections of paths in a list, `IX` 0 up, within the caps of one master.
fn path_sections(paths: &[(bool, &[Seg], &Flag, &Flag)], size: (f64, f64), of: Factor) -> Vec<Section> {
    let mut rows_left = MAX_ROWS;
    paths
        .iter()
        .take(MAX_SECTIONS)
        .enumerate()
        .map(|(n, path)| path_section(u32::try_from(n).unwrap_or(u32::MAX), *path, size, of, &mut rows_left))
        .collect()
}

/// The paths a `Paths` or `Fixed1D` outline holds, in the form [`path_sections`] takes.
fn spec_paths(paths: &'static [PathSpec]) -> Vec<(bool, &'static [Seg], &'static Flag, &'static Flag)> {
    paths.iter().map(|p| (p.fill, p.segs, &p.no_show, &p.no_line)).collect()
}

/// The `Geometry` sections of a master: `IX` 0 up, each one path, `NoFill` 0 for a path that takes the fill. A master made by code is held to [`MAX_SECTIONS`] sections and [`MAX_ROWS`] rows
/// in all (the catalogue test, [`caps_problem`], fails a master that goes past them, and a build never does).
fn geometry(spec: &MasterSpec) -> Vec<Section> {
    geometry_at(spec, (spec.width, spec.height))
}

/// [`geometry`] for a box of `size`: a master with a US and a metric size draws each at its own.
fn geometry_at(spec: &MasterSpec, size: (f64, f64)) -> Vec<Section> {
    outline_sections(&spec.outline, size, Factor::Shape)
}

/// The `Geometry` sections an outline draws in a box of `w` by `h`: a master's own, or a member's of a group master. A fixed length in one is written times the factor of the drop scale that `of`
/// says where to read: the shape's own, or the group's for a member.
fn outline_sections(outline: &Outline, (w, h): (f64, f64), of: Factor) -> Vec<Section> {
    work::geometry();
    match outline {
        Outline::Connector(_) => {
            let mut section = flagged_section(0, false);
            section.rows.push(seg_row(1, &Seg::Move(fw(0.0), fh(0.0)), w, h, of));
            section.rows.push(seg_row(2, &Seg::Line(fw(1.0), fh(0.0)), w, h, of));
            vec![section]
        }
        Outline::Ellipse => {
            // `Ellipse` is the section's only row.
            let mut section = flagged_section(0, true);
            section.rows.push(ellipse_row(1, w, h));
            vec![section]
        }
        Outline::Polygon(vertices) => {
            let mut section = flagged_section(0, true);
            // The path comes back to its first vertex: no row closes a path, the end meets the start.
            let closed = vertices.iter().chain(vertices.first());
            for (i, (fx, fy)) in closed.enumerate() {
                let kind = if i == 0 { "MoveTo" } else { "LineTo" };
                let ix = u32::try_from(i + 1).unwrap_or(u32::MAX);
                section.rows.push(row(ix, Some(kind), vec![("X", share("Width", *fx, w)), ("Y", share("Height", *fy, h))]));
            }
            vec![section]
        }
        Outline::Paths { paths, .. } | Outline::Fixed1D { paths, .. } => path_sections(&spec_paths(paths), (w, h), of),
        Outline::Code { build, .. } => {
            let built = build();
            let paths: Vec<(bool, &[Seg], &Flag, &Flag)> = built.iter().map(|p| (p.fill, p.segs.as_slice(), &p.no_show, &p.no_line)).collect();
            path_sections(&paths, (w, h), of)
        }
        // A group has no geometry of its own: its members draw (`group_master`).
        Outline::Group { .. } => Vec::new(),
        // A record has no outline in the program: its drawing is in its stencil's file.
        Outline::Record(_) => Vec::new(),
    }
}

/// How many sections and rows an outline would have, before the caps cut them.
fn outline_size(outline: &Outline) -> (usize, usize) {
    match outline {
        Outline::Connector(_) => (1, 2),
        Outline::Ellipse => (1, 1),
        Outline::Polygon(vertices) => (1, vertices.len().saturating_add(1)),
        Outline::Paths { paths, .. } | Outline::Fixed1D { paths, .. } => {
            (paths.len(), paths.iter().map(|p| p.segs.len()).fold(0, usize::saturating_add))
        }
        Outline::Code { build, .. } => {
            let built = build();
            (built.len(), built.iter().map(|p| p.segs.len()).fold(0, usize::saturating_add))
        }
        Outline::Group { .. } | Outline::Record(_) => (0, 0),
    }
}

/// How many sections, rows and connection points the master would have, before the caps cut them: `(sections, rows, points)`. **A group master's are its members' together** (and its own points).
#[allow(dead_code, reason = "read by the catalogue's tests")]
fn size_of(spec: &MasterSpec) -> (usize, usize, usize) {
    let (sections, rows) = outline_size(&spec.outline);
    match &spec.outline {
        Outline::Group { members, .. } => {
            let (member_sections, member_rows, member_points) = group_master::size_of_members(members, outline_size);
            (sections.saturating_add(member_sections), rows.saturating_add(member_rows), spec.points.len().saturating_add(member_points))
        }
        _ => (sections, rows, spec.points.len()),
    }
}

/// What is wrong with the master's size, in words: more than [`MAX_SECTIONS`] `Geometry` sections, [`MAX_ROWS`] rows or [`MAX_POINTS`] connection points. The catalogue's test calls it for
/// every master, so a master made by code that grows past what the engine reads is found by a test and not by a drawing.
#[allow(dead_code, reason = "read by the catalogue's tests")]
pub(crate) fn caps_problem(spec: &MasterSpec) -> Option<String> {
    let (sections, rows, points) = size_of(spec);
    let mut said = Vec::new();
    for (count, most, what) in [(sections, MAX_SECTIONS, "Geometry sections"), (rows, MAX_ROWS, "rows"), (points, MAX_POINTS, "connection points")] {
        if count > most {
            said.push(format!("{count} {what}, past {most}"));
        }
    }
    if let Outline::Group { members, .. } = &spec.outline
        && members.len() > group_master::MAX_MEMBERS
    {
        said.push(format!("{} members, past {}", members.len(), group_master::MAX_MEMBERS));
    }
    (!said.is_empty()).then(|| format!("{}: {}", spec.id, said.join(", ")))
}

/// The `Connection` section: a row for each point, `IX` 0 up, at most [`MAX_POINTS`].
fn connections(spec: &MasterSpec) -> Section {
    connections_at(spec, (spec.width, spec.height))
}

/// [`connections`] for a box of `size`.
fn connections_at(spec: &MasterSpec, size: (f64, f64)) -> Section {
    connection_section(spec.points, size, Factor::Shape)
}

/// The `Connection` section of `points` in a box of `w` by `h`; a fixed distance in one follows the drop scale by the factor `of` reads.
fn connection_section(points: &[Point], (w, h): (f64, f64), of: Factor) -> Section {
    let mut section = Section::new("Connection", None);
    for (i, p) in points.iter().take(MAX_POINTS).enumerate() {
        let ix = u32::try_from(i).unwrap_or(u32::MAX);
        section.rows.push(row(
            ix,
            None,
            vec![("X", p.x.cell(w, h, of)), ("Y", p.y.cell(w, h, of)), ("DirX", plain(p.dx)), ("DirY", plain(p.dy)), ("Type", plain(0.0))],
        ));
    }
    section
}

/// The one shape of a master, as a drawing of `units` gets it.
fn master_shape(spec: &MasterSpec, units: Units) -> Shape {
    let (w, h) = spec.size_in(units);
    // Linked to the root style, as the shapes of real files are, so that the look is read from it (a shape with no link reads none).
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    let cells = &mut sheet.cells;
    // The master's shape sits with its box at the origin of the master (our choice).
    put(cells, "PinX", length_formula("Width*0.5", w * 0.5));
    put(cells, "PinY", length_formula("Height*0.5", h * 0.5));
    // A scaled master's size in drawing units is its size on paper times the denominator of its scale (`scale.rs`): written with all its digits.
    let rescaled = scale::rescales(spec, units);
    let size_cell = |n: f64| if rescaled { meta::exact_length(n) } else { length(n) };
    put(cells, "Width", size_cell(w));
    put(cells, "Height", size_cell(h));
    // The formulas written on creation.
    put(cells, "LocPinX", length_formula("Width*0.5", w * 0.5));
    put(cells, "LocPinY", length_formula("Height*0.5", h * 0.5));
    // A line end is drawn pointing right with its pin on its tip.
    line_ends::pin_at_tip(spec, cells, w, h);
    for flat in ["Angle", "FlipX", "FlipY", "ResizeMode"] {
        put(cells, flat, plain(0.0));
    }
    // The text block is the shape, or the part of it the master names.
    let text = spec.text_box();
    let (centre_x, centre_y) = (text.x + text.w / 2.0, text.y + text.h / 2.0);
    put(cells, "TxtPinX", length_formula(&format!("Width*{}", number_text(centre_x)), centre_x * w));
    put(cells, "TxtPinY", length_formula(&format!("Height*{}", number_text(centre_y)), centre_y * h));
    put(cells, "TxtLocPinX", length_formula("TxtWidth*0.5", text.w * w * 0.5));
    put(cells, "TxtLocPinY", length_formula("TxtHeight*0.5", text.h * h * 0.5));
    put(cells, "TxtWidth", length_formula(&format!("Width*{}", number_text(text.w)), text.w * w));
    put(cells, "TxtHeight", length_formula(&format!("Height*{}", number_text(text.h)), text.h * h));
    put(cells, "TxtAngle", plain(0.0));
    if let Some(look) = spec.look() {
        for (name, value) in [("BeginX", 0.0), ("BeginY", 0.0), ("EndX", w), ("EndY", 0.0)] {
            put(cells, name, length(value));
        }
        // The line ends, the pattern and the route are the master's: an instance inherits them.
        for (name, cell) in look.cells() {
            put(cells, name, cell);
        }
        if spec.is_fixed_1d() {
            // Route style 16 (centre to centre) keeps its geometry: a glued end that moves is followed, and no route is laid over the figure.
            put(cells, "ShapeRouteStyle", plain(16.0));
        }
    }
    // **Splitting** (the owner's ruling of 2026-11-30; the reference's masters hold 1): a two-dimensional master may cut a connector it
    // lands on (`ShapeSplit`), and a connector master may be cut (`ShapeSplittable`), so that a drawing saved from DiaCraft splits wherever it is opened; a figure drawn along a line (`Fixed1D`)
    // holds neither (`draw/connector_split.rs`).
    if !spec.is_connector() {
        put(cells, "ShapeSplit", plain(1.0));
    } else if !spec.is_fixed_1d() {
        put(cells, "ShapeSplittable", plain(1.0));
    }
    sheet.sections.extend(geometry_at(spec, (w, h)).into_iter().map(Arc::new));
    sheet.sections.push(Arc::new(connections_at(spec, (w, h))));
    // A group of compartments is as tall as they are, and holds what that needs; a dress says otherwise below (`group_master`).
    if let Outline::Group { members, .. } = &spec.outline {
        group_master::group_cells(members, &mut sheet);
    }
    // A position of the Organization Chart Shapes also holds its look, its Shape Data, its marker and the text that shows two of the fields. Any other master's dress does the same by data.
    #[cfg(feature = "stencil-tables")]
    let position = orgchart::is_position(spec).then(|| Arc::new(orgchart::decorate(spec, &mut sheet)));
    #[cfg(not(feature = "stencil-tables"))]
    let position: Option<Arc<diacraft_doc::Text>> = None;
    let text = match position {
        Some(text) => Some(text),
        None => spec.dress().and_then(|dress| dress::decorate(dress, &mut sheet, Factor::Shape)).map(Arc::new),
    };
    let (kind, children) = match &spec.outline {
        Outline::Group { members, .. } => (ShapeType::Group, ShapeList::from_vec(group_master::build_members(spec, members))),
        _ => (ShapeType::Shape, ShapeList::default()),
    };
    let mut shape = Shape {
        id: MASTER_SHAPE_ID,
        name: Some(Arc::from(spec.name)),
        name_u: Some(Arc::from(spec.name)),
        kind,
        sheet: Arc::new(sheet),
        text,
        children,
        ..Shape::new(MASTER_SHAPE_ID)
    };
    // The inks, weights and ends of an Embellishments master, on the shape and each member: no table of outlines says them.
    #[cfg(feature = "stencil-tables")]
    embellishments::paint(spec, &mut shape);
    // The rows and the exact size a master of the catalogue holds besides its figure and its dress (`meta`).
    let dressed = meta::catalog_of(spec).is_some_and(|catalog| meta::dress_master(catalog, units, (w, h), &mut shape));
    // A size the scale changed is no whole number of the nine decimals the builder rounds to either: what a formula gives is worked out again.
    let resized = dressed || rescaled;
    // What the family changes of its masters, last, and held to the caps of a master (`family::Family::finish`).
    if let Some(finish) = catalogue::current().finisher_of(spec) {
        finish(spec, units, &mut shape);
        cap_shape(&mut shape);
    }
    // The one-dimensional masters whose size follows a rule of their own take their frame and figure from it (`own_frames.rs`).
    #[cfg(feature = "stencil-tables")]
    own_frames::apply(spec, units, &mut shape);
    // A one-dimensional master whose size cells hold the run of its ends or a thickness of their own.
    let framed = link_frame::apply(spec, &mut shape);
    // A text a cell of the master holds says `STR` (the unit of a string): the master's cells are the ones an instance inherits, and a program that reads the `U`
    // takes a text with none for a number it cannot read. The tables say it where they make a cell, and this is what no table forgot.
    shape.fit_string_units();
    if resized || framed {
        meta::forget_values(&mut shape);
    }
    // After the values to work out again are forgotten: what a theme answers has none to work out in a build.
    #[cfg(feature = "stencil-tables")]
    uml_class::ask_the_theme(spec.id, &mut shape);
    shape
}

/// Whether a drop of `spec` on a page of `units` makes a group: a group master, or a master whose family's finisher gives it members. The store answers (`store.rs`).
pub(crate) fn drops_as_group(spec: &MasterSpec, units: Units) -> bool {
    store::drops_as_group(spec, units)
}

/// What a family's finisher made, cut to the caps of one master: [`MAX_SECTIONS`] `Geometry` sections, [`MAX_ROWS`] rows of them and [`MAX_POINTS`] connection points over the shape and its
/// members, and at most [`group_master::MAX_MEMBERS`] members.
fn cap_shape(shape: &mut Shape) {
    if shape.children.len() > group_master::MAX_MEMBERS {
        shape.children = shape.children.iter().take(group_master::MAX_MEMBERS).cloned().collect();
    }
    let mut room = Room { geometry: MAX_SECTIONS, geometry_rows: MAX_ROWS, points: MAX_POINTS };
    room.cut(shape);
    for at in 0..shape.children.len() {
        if let Some(member) = shape.children.get_mut(at) {
            room.cut(Arc::make_mut(member));
        }
    }
}

/// What is left of the caps of one master ([`cap_shape`]).
struct Room {
    geometry: usize,
    geometry_rows: usize,
    points: usize,
}

impl Room {
    fn cut(&mut self, shape: &mut Shape) {
        let sheet = Arc::make_mut(&mut shape.sheet);
        // The `Geometry` sections past the room are taken out, the first ones kept.
        let geometry: Vec<*const Section> = sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").map(Arc::as_ptr).collect();
        if geometry.len() > self.geometry {
            let past = geometry.get(self.geometry..).unwrap_or_default();
            sheet.remove_sections(|s| past.contains(&std::ptr::from_ref(s)));
        }
        self.geometry = self.geometry.saturating_sub(geometry.len());
        for section in &mut sheet.sections {
            let left = match section.name.as_str() {
                "Geometry" => &mut self.geometry_rows,
                "Connection" => &mut self.points,
                _ => continue,
            };
            if section.rows.len() > *left {
                let past: Vec<usize> = (*left..section.rows.len()).collect();
                Arc::make_mut(section).remove_rows(&past);
            }
            *left = left.saturating_sub(section.rows.len());
        }
    }
}

/// Whether a sheet holds a formula that has no value yet: a cell a dress or a flag gave as a formula alone.
fn has_unsettled(sheet: &Sheet) -> bool {
    let bare = |cell: &Cell| matches!(cell.formula, diacraft_doc::FormulaSlot::Local(_)) && cell.value.is_none();
    sheet.cells.values().any(bare) || sheet.sections.iter().any(|s| s.cells.values().any(bare) || s.rows.iter().any(|r| r.cells.values().any(bare)))
}

/// Whether a shape or any member of it holds a formula that has no value yet (a group master's members do).
fn shape_has_unsettled(shape: &Shape) -> bool {
    has_unsettled(&shape.sheet) || shape.children.iter().any(|member| shape_has_unsettled(member))
}

/// A master whose cells that hold a formula and no value are worked out: the master is calculated alone, in a document of its own, so that **a cached value is what its formula gives at the
/// master's default Shape Data and size**, and a table never repeats a number a formula computes. A master that cannot be settled (the budget is spent) is returned as it was.
fn settle_values(master: Master) -> Master {
    let id = master.id;
    let mut scratch = Document::new_blank();
    if scratch.add_master(master.clone()).is_err() {
        return master;
    }
    let report =
        maths::with_same_maths(|| diacraft_calc::commit(&mut scratch, &diacraft_calc::Budget::default(), diacraft_calc::EvalOptions::default()));
    if report.budget_exhausted {
        return master;
    }
    match scratch.master(id) {
        Some(settled) => (**settled).clone(),
        None => master,
    }
}

/// The master `spec` describes, as it is written into a US drawing under `id`: what the catalogue's tests read.
#[cfg(test)]
fn build_master(spec: &MasterSpec, id: u32) -> Master {
    build_master_in(spec, id, Units::Us)
}

/// The master `spec` describes, as it is written under `id` into a drawing whose page is of `units`.
fn build_master_in(spec: &MasterSpec, id: u32, units: Units) -> Master {
    // A descriptor made of the index is built from the tables of its master, which only a build with them has (the store asks no other to build one).
    #[cfg(feature = "stencil-tables")]
    if spec.record().is_some()
        && let Some(table) = catalogue::table_spec(spec.id)
    {
        return catalogue::with_tables(|| build_master_in(table, id, units));
    }
    work::master();
    let (width, height) = spec.size_in(units);
    let mut page_sheet = Sheet::default();
    // A size a source gives keeps all its digits, and so does one its scale made.
    let exact = spec.catalog().is_some_and(|c| c.sizes != Sizes::Own) || scale::rescales(spec, units);
    for (name, value) in [("PageWidth", width), ("PageHeight", height)] {
        put(&mut page_sheet.cells, name, if exact { meta::exact_length(value) } else { length(value) });
    }
    // The master's own drawing scale (`scale.rs`): the table's for a master of a stencil it holds, written after the units below so that it shows the units the table
    // gives; 1:1 for every other master, as before.
    let scaled = scale::of(spec, units).is_some();
    if !scaled {
        for name in ["PageScale", "DrawingScale"] {
            put(&mut page_sheet.cells, name, length(1.0));
        }
    }
    if spec.has_unit_sizes() && units == Units::Metric {
        meta::show_in_millimetres(&mut page_sheet);
    }
    if scaled {
        scale::put_page_scale(spec, units, &mut page_sheet);
    }
    let guid = spec.guid_for(units);
    let mut raw = diacraft_doc::RawAttrs::new();
    raw.push("BaseID", &guid);
    if spec.is_hidden() {
        raw.push("Hidden", "1");
    }
    // The `UniqueID` is made last, from what the master holds (`unique.rs`): the `BaseID` is the fixed identity and the `UniqueID` tells the master apart from every other in the first three groups.
    let mut master = Master {
        id,
        name: Some(Arc::from(spec.name)),
        name_u: Some(Arc::from(spec.name)),
        pattern_flags: Some(meta::pattern_flags_of(spec)),
        sheet: Arc::new(page_sheet),
        raw,
        ..Master::default()
    };
    let mut shape = master_shape(spec, units);
    whole_text_rows(&mut shape);
    master.shapes.push(Arc::new(shape));
    if master.shapes.iter().any(|shape| shape_has_unsettled(shape)) {
        master = settle_values(master);
    }
    master.unique_id = Some(Arc::from(unique::unique_id_of(spec, &master).as_str()));
    master
}

/// **For every master the catalogue builds** (0.2.5's, carried to the stencils of 0.2.6, whose families build their text rows with [`row`] and not
/// [`text_row`]): each `Character` and `Paragraph` row of `IX` 1 or more of `shape` and of every shape inside it holds every text cell of the root's table, so that a reader of the file takes
/// none of them from the styles, which hold row 0 alone. A cell a row holds is never changed, and a sheet with no such row is not copied.
fn whole_text_rows(shape: &mut Shape) {
    let lacks = |section: &Section| {
        matches!(section.name.as_str(), "Character" | "Paragraph")
            && section.rows.iter().any(|row| {
                row.ix.is_some_and(|ix| ix >= 1)
                    && diacraft_doc::root_text::row_cells(section.name.as_str()).any(|cell| !row.cells.contains_key(cell.name))
            })
    };
    if shape.sheet.sections.iter().any(|section| lacks(section)) {
        let sheet = Arc::make_mut(&mut shape.sheet);
        for section in sheet.sections.iter_mut().filter(|section| lacks(section)) {
            let section = Arc::make_mut(section);
            let name = section.name.as_str().to_owned();
            for row in section.rows.iter_mut().filter(|row| row.ix.is_some_and(|ix| ix >= 1)) {
                diacraft_doc::root_text::complete_row_cells(&name, &mut Arc::make_mut(row).cells);
            }
        }
    }
    for at in 0..shape.children.len() {
        if let Some(child) = shape.children.get_mut(at) {
            whole_text_rows(Arc::make_mut(child));
        }
    }
}

/// The most masters a master brings in a chain (a master that brings another that brings another): a chain past it is left as far as it went.
const MAX_BRING_DEPTH: usize = 4;

/// The `ID` of the master `spec` is in `doc`, copying the master in when the document has none of it, in the size of the units of the drawing's own page ([`Units::of_drawing`]). Whether it has
/// is decided by the one matcher ([`find_same_master`]): a built-in master is known by its fixed `BaseID`, whatever `UniqueID` the drawing's copy holds. The copy this adds keeps
/// its own `UniqueID` (`unique.rs`) unless the first three groups of it are another master's (`bring::unique_id_for`).
/// **The masters it brings** (`More::brings`: a connector's line end) are copied in first, each by the same rule.
/// **The master comes from the store** (`store.rs`): built from the tables, or read from its stencil's file, which can fail.
pub fn ensure_master(doc: &mut Document, spec: &MasterSpec) -> Result<u32, MasterError> {
    let units = Units::of_drawing(Some(doc));
    ensure_master_in(doc, spec, units)
}

/// [`ensure_master`] for a page of `units`: a master with a US and a metric size is the one of those units, and a drawing keeps one of each it was given.
pub fn ensure_master_in(doc: &mut Document, spec: &MasterSpec, units: Units) -> Result<u32, MasterError> {
    ensure_master_within(doc, spec, units, MAX_BRING_DEPTH)
}

fn ensure_master_within(doc: &mut Document, spec: &MasterSpec, units: Units, depth: usize) -> Result<u32, MasterError> {
    // The probe names the master by its `BaseID` alone: the `UniqueID` this build would give it costs the master built to make.
    let mut probe = Master::default();
    probe.raw.push("BaseID", &spec.guid_for(units));
    if let Some(found) = find_same_master(doc, &probe, Identity { unique_is_unique: false, base_is_unique: true }) {
        return Ok(found);
    }
    // What the master needs is had before anything is added, so that a stencil file that cannot be used leaves the drawing as it was.
    store::ready(spec, units)?;
    if depth > 0 {
        for id in store::brings(spec) {
            if let Some(brought) = find_any(id).filter(|m| !std::ptr::eq(*m, spec)) {
                ensure_master_within(doc, brought, units, depth - 1)?;
            }
        }
    }
    let id = doc.masters.iter().map(|m| m.id).max().map_or(Some(1), |highest| highest.checked_add(1)).ok_or(DocError::IdsExhausted)?;
    let mut master = store::master(spec, id, units)?;
    master.unique_id = bring::unique_id_for(doc, master.unique_id.as_deref());
    doc.add_master(master)?;
    Ok(id)
}

#[cfg(test)]
mod batch_tests;
#[cfg(test)]
mod catalogue_tests;
#[cfg(test)]
mod flowchart_tests;
#[cfg(test)]
mod group_master_tests;
#[cfg(test)]
mod lazy_tests;
#[cfg(test)]
mod registry_tests;
#[cfg(test)]
mod series_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tree_tests;
