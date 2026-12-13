//! A synthetic built-in catalogue of thousands of masters, for the tests and the measurements of what listing, searching and dropping cost. The 0.2.6 catalogue is planned to
//! hold about six thousand masters, and the shipped one holds a few hundred, so a cost that grows with the square of the count does not show on it. **Compiled only with the `test-support`
//! feature**: no program carries it, and no data file holds it. Everything is generated here.
//!
//! [`install`] makes the calling thread's engine read the shipped stencils followed by the synthetic ones: [`FAMILIES`] families of [`PER_FAMILY`] masters, the first [`OPEN_FAMILIES`] open in a
//! new session and the rest closed. The last master of the last family, `syn-23.needle` (**"Zephyr Needle"**), is the late match a search must find; a second "Zephyr" in the same family is
//! hidden. Every fourth master is made by code, with [`HEAVY_ROWS`] rows, as the heavy ones of a real batch are.
//!
//! The families stand after the shipped stencils and take series 100 to 123. **Maintenance:** no shipped stencil has one of these today. One that takes one would share identities with a family
//! here, and the number to change is the fixture's: it keeps no series from a stencil.
//!
//! **High series**. [`install_high_series`] is a catalogue of its own: three closed families of two masters at series 255, 256 and 65,535 (the end of the old range, the first
//! series past it, and the last the four hexadecimal digits of a GUID hold) and **no shipped stencil**, so that a stencil may take any of those series and the tests still meet none of its
//! identities.
//!
//! **Folders**. The families stand in the five categories in turn, and three closed ones in folders inside them, so that the tree is driven with folders no shipped stencil stands
//! in yet: [`NESTED`] has `syn-07` in Business > Charts and Graphs and `syn-12` in a folder inside that, and `syn-17` in Maps and Floor Plans > Building Plan
//! (the documented paths; the families are the tests' own).
//!
//! **Registration**. [`registry::install`] is a catalogue of the shipped stencils and three of a family of the tests' own, which says everything a family can.
//!
//! **Spans**. [`spans::install`] is the shipped catalogue and the one-dimensional masters of that no shipped family holds.
//!
//! **Legacy shapes**. [`legacy::install`] is the shipped catalogue and the first batch's Basic shapes as they were, under ids of their own, for the tests of operations on
//! such a known box.
//!
//! **Members**. [`install_members`] is a catalogue of its own and **no shipped stencil**: four stencils of the tests' own, one of which ([`MEMBERS`]) lists its own masters and
//! those of two others, a hidden one among them, so that a listing of a stencil that names its members is held to its costs on a catalogue nothing else has read.

pub mod legacy;
pub mod patterns;
pub mod registry;
pub mod reports;
pub mod spans;

use std::cell::Cell;
use std::marker::PhantomData;
use std::thread::LocalKey;

use super::catalogue::Catalogue;
use super::dress::More;
use super::family::FAMILIES as SHIPPED_FAMILIES;
use super::kit::SIDES;
use super::look::Flag;
use super::tree::{self, Folder};
use super::{Co, MasterSpec, Outline, OwnedPath, Seg, StencilSpec, TextBox, fh, fw};

/// The families the synthetic catalogue adds.
pub const FAMILIES: usize = 24;
/// The masters of a family.
pub const PER_FAMILY: usize = 253;
/// The families open in a new session; the rest are closed.
pub const OPEN_FAMILIES: usize = 4;
/// The masters the synthetic families hold in all: more than the six thousand and fifty of the published list.
pub const MASTERS: usize = FAMILIES * PER_FAMILY;
/// The rows of the geometry of a master made by code (every fourth).
pub const HEAVY_ROWS: usize = 192;

/// The id of the last family.
pub const LAST_FAMILY: &str = "syn-23";
/// The id of the late match, the last master of the last family.
pub const NEEDLE_ID: &str = "syn-23.needle";
/// The name of the late match.
pub const NEEDLE_NAME: &str = "Zephyr Needle";
/// The name two masters share, one early and one late.
pub const SHARED_NAME: &str = "Shared Gadget";
/// The name of the hidden master of the last family, which a search must not find.
pub const HIDDEN_NAME: &str = "Zephyr Hidden";

/// What the two masters of [`SHARED_NAME`] are, as a pair of ids (the first family's and the last's).
pub const SHARED_IDS: [&str; 2] = ["syn-00.m0005", "syn-23.m0005"];

/// The series of the families of [`install_high_series`], in the order of [`HIGH_FAMILIES`].
pub const HIGH_SERIES: [u16; 3] = [255, 256, u16::MAX];
/// The ids of the families of [`install_high_series`].
pub const HIGH_FAMILIES: [&str; 3] = ["syn-hi-00ff", "syn-hi-0100", "syn-hi-ffff"];
/// The masters of each of those families: the ordinals 1 to this, the same in every family.
pub const HIGH_ORDINALS: u16 = 2;

// Business > Charts and Graphs ships: the families stand in that folder, beside its stencils, and not in a second folder of the same name.
static DEEPER: Folder = Folder { id: "syn-test-folder", name: "Test Folder", parent: Some(&tree::CHARTS_GRAPHS), last: false };

/// The closed families that stand in folders inside a category, by their number. The seventeenth stands in the shipped Maps and Floor Plans > Building Plan, which the Building Plan
/// stencils fill: a fixture folder of the same names would be a second category of that name in the menu.
pub static NESTED: [(usize, &Folder); 3] = [(7, &tree::CHARTS_GRAPHS), (12, &DEEPER), (17, &tree::BUILDING_PLAN)];

static HIDDEN: More = More { hidden: true, ..More::NONE };

fn heavy() -> Vec<OwnedPath> {
    let mut segs = vec![Seg::Move(fw(0.0), fh(0.0))];
    for k in 1..HEAVY_ROWS {
        // A zigzag along the bottom, up the right side and back along the top: a long path whose rows are formulas of the box.
        let share = (k as f64) / (HEAVY_ROWS as f64);
        segs.push(Seg::Line(Co { w: share, ..fw(0.0) }, fh(if k.is_multiple_of(2) { 0.0 } else { 1.0 })));
    }
    segs.push(Seg::Line(fw(0.0), fh(0.0)));
    vec![OwnedPath { fill: true, segs, no_show: Flag::Off, no_line: Flag::Off }]
}

fn leak(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

fn master(family: usize, at: usize) -> MasterSpec {
    let last = family == FAMILIES - 1;
    let (id, name, more): (&'static str, &'static str, &'static More) = if last && at == PER_FAMILY - 1 {
        (NEEDLE_ID, NEEDLE_NAME, &More::PLACEABLE)
    } else if last && at == PER_FAMILY - 2 {
        (leak(format!("syn-{family:02}.hidden")), HIDDEN_NAME, &HIDDEN)
    } else {
        let id = leak(format!("syn-{family:02}.m{at:04}"));
        let name = if at == 5 && (family == 0 || last) { SHARED_NAME } else { leak(format!("Synthetic F{family:02} Master {at:04}")) };
        (id, name, &More::PLACEABLE)
    };
    let outline = if at.is_multiple_of(4) {
        Outline::Code { build: heavy, text: TextBox::FULL }
    } else {
        Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (0.8, 1.0), (0.2, 1.0)])
    };
    MasterSpec {
        identity: (u16::try_from(100 + family).unwrap_or(u16::MAX), u16::try_from(at + 1).unwrap_or(u16::MAX)),
        more,
        id,
        name,
        width: 1.0,
        height: 0.75,
        outline,
        points: &SIDES,
    }
}

/// The shipped stencils followed by the synthetic ones. Leaks what it makes: a test process makes it once or twice.
fn build() -> &'static Catalogue {
    let categories: [&'static Folder; 5] = [&tree::GENERAL, &tree::FLOWCHART, &tree::BUSINESS, &tree::SOFTWARE, &tree::NETWORK];
    let mut all: Vec<StencilSpec> = super::shipped_stencils().to_vec();
    for family in 0..FAMILIES {
        let masters: Vec<MasterSpec> = (0..PER_FAMILY).map(|at| master(family, at)).collect();
        let nested = NESTED.iter().find(|(at, _)| *at == family).map(|(_, folder)| *folder);
        all.push(StencilSpec::new(
            leak(format!("syn-{family:02}")),
            leak(format!("Synthetic Family {family:02}")),
            nested.or_else(|| categories.get(family % categories.len()).copied()).unwrap_or(&tree::GENERAL),
            Box::leak(masters.into_boxed_slice()),
            family < OPEN_FAMILIES,
        ));
    }
    Box::leak(Box::new(Catalogue::with_families(Box::leak(all.into_boxed_slice()), SHIPPED_FAMILIES)))
}

/// The high-series families alone. Leaks what it makes, as [`build`] does.
fn build_high_series() -> &'static Catalogue {
    let families = HIGH_SERIES.into_iter().zip(HIGH_FAMILIES).map(|(series, id)| {
        let masters: Vec<MasterSpec> = (1..=HIGH_ORDINALS)
            .map(|ordinal| MasterSpec {
                identity: (series, ordinal),
                more: &More::PLACEABLE,
                id: leak(format!("{id}.m{ordinal}")),
                name: leak(format!("High Series {series:04X} Master {ordinal}")),
                width: 1.0,
                height: 0.75,
                outline: Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (0.8, 1.0), (0.2, 1.0)]),
                points: &SIDES,
            })
            .collect();
        StencilSpec::closed(id, leak(format!("High Series {series:04X}")), &tree::GENERAL, Box::leak(masters.into_boxed_slice()))
    });
    let all: Vec<StencilSpec> = families.collect();
    Box::leak(Box::new(Catalogue::with_families(Box::leak(all.into_boxed_slice()), &[])))
}

thread_local! {
    static INSTALLED: Cell<Option<&'static Catalogue>> = const { Cell::new(None) };
}

/// The catalogue the calling thread reads in place of the shipped one, while a test holds it ([`install`]).
pub(super) fn installed() -> Option<&'static Catalogue> {
    INSTALLED.with(Cell::get)
}

/// For as long as it lives, the engine of the calling thread reads the shipped stencils followed by the synthetic ones. Not `Send`: it is the thread's.
pub struct Installed {
    previous: Option<&'static Catalogue>,
    _thread: PhantomData<*const ()>,
}

impl Drop for Installed {
    fn drop(&mut self) {
        INSTALLED.with(|c| c.set(self.previous));
    }
}

/// Makes the calling thread's engine read the synthetic catalogue. **Make the session after it**: a session opens the stencils that are open by default when it is made.
#[must_use]
pub fn install() -> Installed {
    thread_local! {
        static BUILT: Cell<Option<&'static Catalogue>> = const { Cell::new(None) };
    }
    hold(&BUILT, build)
}

/// For as long as it lives, the engine of the calling thread reads the high-series families and no other stencil (**High series**): a new session opens none, and a test names the one it
/// drops from. **Make the session after it**, as for [`install`].
#[must_use]
pub fn install_high_series() -> Installed {
    thread_local! {
        static BUILT: Cell<Option<&'static Catalogue>> = const { Cell::new(None) };
    }
    hold(&BUILT, build_high_series)
}

/// The stencil of [`install_members`] that a new session has open: six masters, the fourth hidden.
pub const MEMBER_HOME: &str = "syn-mem-home";
/// The stencil that lists its own masters and those of [`MEMBER_HOME`] and [`MEMBER_LATE`]: closed.
pub const MEMBERS: &str = "syn-mem-members";
/// A closed stencil after [`MEMBERS`], two of whose masters it lists.
pub const MEMBER_LATE: &str = "syn-mem-late";
/// A closed stencil after every master [`MEMBERS`] lists: a resolution of the listings never reads it.
pub const MEMBER_AFTER: &str = "syn-mem-after";
/// The master [`MEMBERS`] lists with something that differs there (its layers).
pub const MEMBER_WITH_CONTEXT: &str = "syn-mem-late.m2";
/// The hidden master of [`MEMBER_HOME`], which [`MEMBERS`] lists and no listing shows.
pub const MEMBER_HIDDEN: &str = "syn-mem-home.m4";
/// The word every master of [`install_members`] has in its name.
pub const MEMBER_WORD: &str = "memberwise";

/// What differs for [`MEMBER_WITH_CONTEXT`] in [`MEMBERS`]: no layer.
static LATE_IN_MEMBERS: super::Context = super::Context { layers: Some(&[]), ..super::Context::NONE };

/// The listing of [`MEMBERS`], in order: one of the late stencil's first, two of the home stencil's (the hidden one among them), its own two between, and the late one named last.
static MEMBER_LIST: [super::Member; 6] = [
    super::Member::with(MEMBER_WITH_CONTEXT, &LATE_IN_MEMBERS),
    super::Member::of("syn-mem-home.m2"),
    super::Member::of("syn-mem-members.own1"),
    super::Member::of(MEMBER_HIDDEN),
    super::Member::of("syn-mem-members.own2"),
    super::Member::of("syn-mem-late.m3"),
];

/// [`install_members`]'s catalogue. Leaks what it makes, as [`build`] does.
fn build_members() -> &'static Catalogue {
    // (stencil, masters' ids after the stencil's, series, open in a new session)
    let made: [(&'static str, &[&str], u16, bool); 4] = [
        (MEMBER_HOME, &["m1", "m2", "m3", "m4", "m5", "m6"], 61_000, true),
        (MEMBERS, &["own1", "own2"], 61_001, false),
        (MEMBER_LATE, &["m1", "m2", "m3", "m4"], 61_002, false),
        (MEMBER_AFTER, &["m1", "m2", "m3"], 61_003, false),
    ];
    let all: Vec<StencilSpec> = made
        .into_iter()
        .map(|(stencil, ids, series, open)| {
            let masters: Vec<MasterSpec> = ids
                .iter()
                .zip(1_u16..)
                .map(|(tail, ordinal)| {
                    let id = leak(format!("{stencil}.{tail}"));
                    MasterSpec {
                        identity: (series, ordinal),
                        more: if id == MEMBER_HIDDEN { &HIDDEN } else { &More::PLACEABLE },
                        id,
                        name: leak(format!("Memberwise {stencil} {tail}")),
                        width: 1.0,
                        height: 0.75,
                        outline: Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (0.8, 1.0), (0.2, 1.0)]),
                        points: &SIDES,
                    }
                })
                .collect();
            let spec = StencilSpec::new(stencil, leak(format!("Memberwise {stencil}")), &tree::GENERAL, Box::leak(masters.into_boxed_slice()), open);
            if stencil == MEMBERS { spec.members(&MEMBER_LIST) } else { spec }
        })
        .collect();
    Box::leak(Box::new(Catalogue::with_families(Box::leak(all.into_boxed_slice()), &[])))
}

/// For as long as it lives, the engine of the calling thread reads the four stencils of **Members** and no other: a new session opens [`MEMBER_HOME`]. Each thread makes its catalogue
/// the first time it asks, so a test that installs it first meets a catalogue whose tables no listing or lookup has made. **Make the session after it**, as for [`install`].
#[must_use]
pub fn install_members() -> Installed {
    thread_local! {
        static BUILT: Cell<Option<&'static Catalogue>> = const { Cell::new(None) };
    }
    hold(&BUILT, build_members)
}

/// Makes the calling thread's engine read the catalogue `built` holds, made by `make` the first time.
pub(super) fn hold(built: &'static LocalKey<Cell<Option<&'static Catalogue>>>, make: fn() -> &'static Catalogue) -> Installed {
    let all = built.with(|b| {
        b.get().unwrap_or_else(|| {
            let made = make();
            b.set(Some(made));
            made
        })
    });
    Installed { previous: INSTALLED.with(|c| c.replace(Some(all))), _thread: PhantomData }
}
