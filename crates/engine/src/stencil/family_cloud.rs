//! **The generic cloud family** (0.2.6; `-*.md`): 743 masters in 18 stencils of the Network category, which
//! stand for a cloud provider's sets without naming one. Cloud General is the stencil of the first batches registered as `cloud` (series 19, its masters in
//! `cloud.rs`); the 17 others are this family's, series 540 to 556, closed in a new session.
//!
//! * Our rule, each spec's: every name is DiaCraft's generic one, the tooltip is the name, and the search words are the words of the
//!   master's purpose that its name does not hold, with its stencil's subject ([`masters::WORDS`]). No provider, product or mark is named in a name, a tooltip,
//!   a search word, a label or a stencil's title.
//! * (ours, each spec's R5): a service master drops at the family's size (0.5 in, a status glyph 0.8 in), shows its name below the picture as
//!   its text, holds no Shape Data, and has four inward points: at the middles of the top, left and right sides and one at the middle under the name's last line,
//!   0.15 in below the bottom edge for each line the name takes (one line up to 18 characters, two up to 33, three beyond). Its one handle is DiaCraft's icon
//!   default, Reposition Text, which carries the name's block; it has no menu item of its own ([`build`]).
//! * (ours, each spec's R6 and the owner's ruling of 2026-11-29 on the glyphs): a rounded square tile in one hue of DiaCraft's per stencil
//!   ([`HUES`], chosen so that no stencil takes the hue a provider gives the same kind of service), with a white line glyph of the subject on the icon grid.
//!   Each glyph is written in words beside its master first ([`Glyph::words`] (a)), and drawn from them with a Tabler outline icon (MIT, the
//!   published definitions of `stencil::icon_data`); every master found one that fits, so the family draws no picture of its own.
//! * Our rule: a status glyph whose name ends in "outline" is the tile's outline and the glyph in the hue, unfilled; "Success, blue" is the one
//!   master whose tile takes another hue, the blue its name says.
//! * Our rule: the masters of Cloud Groups are containers in DiaCraft's container style: a frame, a heading band along the top that
//!   holds the name, and a badge of the subject at its left; twelve inward points at a quarter, a half and three quarters of each side, in the order of each
//!   master's first import key; the two plain group containers have no badge, no point and drop on the layer Container. A drop makes an empty container that
//!   takes a shape put in it as a member (`Role::Container`); no Shape Data, no handle and no menu item.
//! * The owner's ruling of 2026-11-29 on the import keys; README: the reference's 1,542 master names are import keys in one data
//!   file read only when a drawing is read ([`import`]); none of them is a name, an alias or a search word.

use diacraft_doc::Shape;

use super::container::Side;
use super::dress::{Dress, Role};
use super::family::Family;
use super::meta::{Catalog, Points, Sizes, Units, mm};
use super::{MasterSpec, More, Outline, Point, StencilSpec, fk, fw, names, pc, pt, tree};
use crate::iconset::IconDef;

mod build;
#[cfg(test)]
pub(in crate::stencil) use crate::stencil::cloud_import as import;
mod masters;
#[cfg(test)]
mod tests;

pub(in crate::stencil) use masters::GENERAL;

const MM_PER_INCH: f64 = 25.4;
/// How far below the bottom edge the last point sits for each line of the name, in inches on the master's paper.
pub(super) const LINE_IN: f64 = 0.15;

/// What a master draws: its glyph in words, written from its purpose before it was drawn, and the published outline drawn from them.
#[derive(Clone, Copy, Debug)]
pub(super) struct Glyph {
    #[allow(dead_code, reason = "the glyph in words is the record each picture was drawn from, which the family's tests read")]
    pub words: &'static str,
    pub icon: &'static IconDef,
}

/// The hue of each stencil's tiles, as red, green and blue: DiaCraft's own, one per stencil, of one lightness so that the white glyph reads on
/// each. The two neutral ones are the general pieces' and the containers'.
pub(super) const HUES: [(&str, (u8, u8, u8)); 18] = [
    ("cloud", (84, 96, 112)),
    ("cloud-ai", (44, 79, 150)),
    ("cloud-analytics", (79, 150, 44)),
    ("cloud-apps-media", (150, 44, 115)),
    ("cloud-compute", (44, 115, 150)),
    ("cloud-containers", (44, 150, 150)),
    ("cloud-databases", (44, 44, 150)),
    ("cloud-devtools", (150, 150, 44)),
    ("cloud-groups", (73, 97, 121)),
    ("cloud-integration", (115, 44, 150)),
    ("cloud-iot", (44, 150, 115)),
    ("cloud-management", (44, 150, 79)),
    ("cloud-migration", (150, 115, 44)),
    ("cloud-networking", (150, 52, 44)),
    ("cloud-security", (79, 44, 150)),
    ("cloud-specialised", (150, 44, 79)),
    ("cloud-status", (73, 105, 121)),
    ("cloud-storage", (150, 88, 44)),
];

/// The hue of a master of no stencil of the table (none is): the general pieces'.
const NEUTRAL: (u8, u8, u8) = (84, 96, 112);

/// The blue of "Success, blue".
pub(super) const BLUE: (u8, u8, u8) = (37, 99, 235);

/// Every master wears nothing of the generic dress: the finisher writes what it holds.
static PLAIN: More = More { dress: None, hidden: false, brings: &[] };

/// A container of Cloud Groups: DiaCraft's container role, its heading along the top.
static GROUP_DRESS: Dress = Dress { role: Role::Container { heading: Side::Top, margin_in: 0.25 }, ..Dress::NONE };
static GROUP_MORE: More = More { dress: Some(&GROUP_DRESS), hidden: false, brings: &[] };

/// The placeholder outline of a picture, its box: the finisher writes its geometry in its place.
const PICTURE: Outline = Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);

/// The point under a name of `lines` lines: a fixed length below the bottom edge, which follows the drop scale.
const fn under(lines: f64) -> Point {
    pc(fw(0.5), fk(-LINE_IN * lines), 0.0, 0.0)
}

/// The four points of a service master whose name takes one, two or three lines: the top, left and right middles, then the one under the name.
static POINTS_1: [Point; 4] = [pt(0.5, 1.0, 0.0, 0.0), pt(0.0, 0.5, 0.0, 0.0), pt(1.0, 0.5, 0.0, 0.0), under(1.0)];
static POINTS_2: [Point; 4] = [pt(0.5, 1.0, 0.0, 0.0), pt(0.0, 0.5, 0.0, 0.0), pt(1.0, 0.5, 0.0, 0.0), under(2.0)];
static POINTS_3: [Point; 4] = [pt(0.5, 1.0, 0.0, 0.0), pt(0.0, 0.5, 0.0, 0.0), pt(1.0, 0.5, 0.0, 0.0), under(3.0)];

/// A container's twelve points, from the top's left quarter round to the right (the order of the containers whose first import key has its
/// heading across the top) ...
static TOP_POINTS: [Point; 12] = [
    pt(0.25, 1.0, 0.0, 0.0),
    pt(0.5, 1.0, 0.0, 0.0),
    pt(0.75, 1.0, 0.0, 0.0),
    pt(1.0, 0.75, 0.0, 0.0),
    pt(1.0, 0.5, 0.0, 0.0),
    pt(1.0, 0.25, 0.0, 0.0),
    pt(0.75, 0.0, 0.0, 0.0),
    pt(0.5, 0.0, 0.0, 0.0),
    pt(0.25, 0.0, 0.0, 0.0),
    pt(0.0, 0.25, 0.0, 0.0),
    pt(0.0, 0.5, 0.0, 0.0),
    pt(0.0, 0.75, 0.0, 0.0),
];

/// ... and from the left side's lower quarter up, then the bottom, the right side and the top (the order of the three whose first key starts at the side).
static SIDE_POINTS: [Point; 12] = [
    pt(0.0, 0.25, 0.0, 0.0),
    pt(0.0, 0.5, 0.0, 0.0),
    pt(0.0, 0.75, 0.0, 0.0),
    pt(0.75, 0.0, 0.0, 0.0),
    pt(0.5, 0.0, 0.0, 0.0),
    pt(0.25, 0.0, 0.0, 0.0),
    pt(1.0, 0.25, 0.0, 0.0),
    pt(1.0, 0.5, 0.0, 0.0),
    pt(1.0, 0.75, 0.0, 0.0),
    pt(0.25, 1.0, 0.0, 0.0),
    pt(0.5, 1.0, 0.0, 0.0),
    pt(0.75, 1.0, 0.0, 0.0),
];

/// The metric sizes of the containers (each import key's M5): the most, the side-started ones and the two plain ones.
const GROUP_MM: (f64, f64) = (66.29, 68.07);
const SIDE_GROUP_MM: (f64, f64) = (73.41, 63.5);
const PLAIN_GROUP_MM: (f64, f64) = (76.2, 50.8);

/// The descriptor of a service or status master: its id, identity, side in millimetres and the lines its name takes.
const fn icon(id: &'static str, identity: (u16, u16), side_mm: f64, lines: u8) -> MasterSpec {
    let side = side_mm / MM_PER_INCH;
    let points: &'static [Point] = match lines {
        1 => &POINTS_1,
        2 => &POINTS_2,
        _ => &POINTS_3,
    };
    MasterSpec { identity, id, name: names::in_table(&masters::MASTER_NAMES, id), width: side, height: side, outline: PICTURE, points, more: &PLAIN }
}

/// The descriptor of a container: its id, identity and size in millimetres, which chooses its points.
const fn group(id: &'static str, identity: (u16, u16), (width_mm, height_mm): (f64, f64)) -> MasterSpec {
    let points: &'static [Point] = if width_mm == PLAIN_GROUP_MM.0 {
        &[]
    } else if width_mm == SIDE_GROUP_MM.0 {
        &SIDE_POINTS
    } else {
        &TOP_POINTS
    };
    MasterSpec {
        identity,
        id,
        name: names::in_table(&masters::MASTER_NAMES, id),
        width: width_mm / MM_PER_INCH,
        height: height_mm / MM_PER_INCH,
        outline: PICTURE,
        points,
        more: &GROUP_MORE,
    }
}

/// What no source says of the service and status masters (each spec's).
static UNKNOWN_ICON: [&str; 3] = [
    "the handles, menus and style of the masters (the light form records none): DiaCraft gives its icon defaults, a Reposition Text handle and no menu item",
    "the US size (no US file is known; the family's size drops in both units)",
    "what a drop on a scaled page does beyond DiaCraft's drop-scale rules",
];

/// What no source says of the containers.
static UNKNOWN_GROUP: [&str; 2] = [
    "the US size (no US file is known; the metric size drops in both units)",
    "what a drop on a scaled page does beyond DiaCraft's drop-scale rules",
];

/// A service master: 0.5 in, the four points.
static ICON_CAT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(12.7, 12.7)) },
    points: Points::Observed(4),
    unknown: &UNKNOWN_ICON,
    ..Catalog::NONE
};

/// A status glyph: 0.8 in, the four points.
static STATUS_CAT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(20.32, 20.32)) },
    points: Points::Observed(4),
    unknown: &UNKNOWN_ICON,
    ..Catalog::NONE
};

/// A container with its heading across the top: twelve points.
static GROUP_CAT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(GROUP_MM.0, GROUP_MM.1)) },
    points: Points::Observed(12),
    unknown: &UNKNOWN_GROUP,
    ..Catalog::NONE
};

/// A container whose first key starts its points at the side: twelve points.
static SIDE_GROUP_CAT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(SIDE_GROUP_MM.0, SIDE_GROUP_MM.1)) },
    points: Points::Observed(12),
    unknown: &UNKNOWN_GROUP,
    ..Catalog::NONE
};

/// A plain group container: no point, on the layer Container.
static PLAIN_GROUP_CAT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(mm(PLAIN_GROUP_MM.0, PLAIN_GROUP_MM.1)) },
    points: Points::Observed(0),
    layers: &["Container"],
    unknown: &UNKNOWN_GROUP,
    ..Catalog::NONE
};

const fn stencil(id: &'static str, held: &'static [MasterSpec]) -> StencilSpec {
    StencilSpec::closed(id, names::in_table(&masters::STENCIL_NAMES, id), &tree::NETWORK, held)
}

/// The family's 17 stencils, after Cloud General (a stencil of the first batches), in the order of their specs: each directly under Network (each R1).
static STENCILS: [StencilSpec; 17] = [
    stencil("cloud-ai", &masters::AI),
    stencil("cloud-analytics", &masters::ANALYTICS),
    stencil("cloud-apps-media", &masters::APPS_MEDIA),
    stencil("cloud-compute", &masters::COMPUTE),
    stencil("cloud-containers", &masters::CONTAINERS),
    stencil("cloud-databases", &masters::DATABASES),
    stencil("cloud-devtools", &masters::DEVTOOLS),
    stencil("cloud-groups", &masters::GROUPS),
    stencil("cloud-integration", &masters::INTEGRATION),
    stencil("cloud-iot", &masters::IOT),
    stencil("cloud-management", &masters::MANAGEMENT),
    stencil("cloud-migration", &masters::MIGRATION),
    stencil("cloud-networking", &masters::NETWORKING),
    stencil("cloud-security", &masters::SECURITY),
    stencil("cloud-specialised", &masters::SPECIALISED),
    stencil("cloud-status", &masters::STATUS),
    stencil("cloud-storage", &masters::STORAGE),
];

/// The glyph of a master of this family, by its identity; `None` for any other master.
pub(super) fn glyph_of(spec: &MasterSpec) -> Option<&'static Glyph> {
    let (series, at) = spec.identity;
    let (_, held, glyphs) = masters::BY_SERIES.iter().find(|(s, _, _)| *s == series)?;
    let place = usize::from(at.checked_sub(1)?);
    held.get(place).filter(|m| m.id == spec.id)?;
    glyphs.get(place)
}

/// The stencil a master of the family is in: the part of its id before the dot.
pub(super) fn stencil_of(spec: &MasterSpec) -> &'static str {
    spec.id.split_once('.').map_or(spec.id, |(stencil, _)| stencil)
}

/// The hue of a master's tile.
pub(super) fn hue_of(spec: &MasterSpec) -> (u8, u8, u8) {
    if spec.id == "cloud-status.success-blue" {
        return BLUE;
    }
    let stencil = stencil_of(spec);
    HUES.iter().find(|(id, _)| *id == stencil).map_or(NEUTRAL, |(_, hue)| *hue)
}

/// The finisher: the tile and glyph of a service or status master, the frame, heading and badge of a container. Any other family's master is left as it is.
fn finish(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    if let Some(glyph) = glyph_of(spec) {
        build::finish(spec, glyph, units, shape);
    }
}

/// The search words of a master of this family, by its id: one look in a sorted table.
fn keywords(id: &str) -> &'static str {
    if !id.starts_with("cloud") {
        return "";
    }
    masters::WORDS.binary_search_by(|(known, _)| (*known).cmp(id)).ok().and_then(|at| masters::WORDS.get(at)).map_or("", |(_, words)| words)
}

/// The registration of the family: its stencils follow the earlier ones in More Shapes, in the Network category. Cloud General's former title, Cloud
/// Services, still names it in a command.
pub(super) static FAMILY: Family = Family {
    stencils: &STENCILS,
    stencil_names: &masters::STENCIL_NAMES,
    master_names: &masters::MASTER_NAMES,
    stencil_aliases: &[("Cloud Services", "cloud")],
    series: &masters::SERIES,
    catalog: &masters::CATALOG,
    keywords,
    finish: Some(finish),
    ..Family::EMPTY
};
