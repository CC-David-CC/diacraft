//! The families of built-in stencils (`docs/editing-commands.md`, "Stencil families").
//!
//! A **family** is the registration one batch of stencils writes in a module of its own: its stencils, the display names of what it adds, its series of identities, what it knows of its masters
//! ([`Catalog`]), the old and imported names ([`Alias`]), its search words and its finisher. The catalogue reads every family ([`FAMILIES`]) after the stencils of the first batches, and a family
//! adds a stencil, a master, a name, an alias, search words or metadata **without an edit of a shared file**. Nothing here makes a master: the tables are static, and a list and a search read
//! descriptors only.
//!
//! **A stencil that lists another's masters** names its listing in [`Member`]s (`StencilSpec::members`): the definition, its identity and the one master a drawing holds stay the home stencil's, and
//! what differs in this stencil is a [`Context`], applied to the instance a drop from this stencil makes.
#![allow(dead_code, reason = "the vocabulary the families of 0.2.6 are written in: a part of it is used when the family that needs it lands")]

use diacraft_doc::{Document, Shape};

use super::meta::{Catalog, Sizes, Units};
use super::{Folder, MasterSpec, StencilSpec, family_flowchart, family_general};
#[cfg(feature = "stencil-tables")]
use super::{
    family_business_org, family_business_process, family_business_visual, family_cloud, family_drawing_aids, family_engineering_electrical,
    family_engineering_process, family_extras, family_galleries, family_garden, family_icons, family_infographics, family_kubernetes,
    family_maps_building, family_maps_services, family_maps_site, family_network, family_residential, family_schedule, family_software_icons,
    family_software_notation, family_software_systems, family_wireframe, family_workflow,
};
use crate::draw::Problem;

/// Builds a rule's group on `page` of `doc`, centred at (`x`, `y`) in the drawing's units, with `k` drawing units to a paper inch, every shape's `ID` above `above` and above every
/// `ID` on the page. A refusal leaves the document as it was (the caller edits a copy).
pub(crate) type BuildGroup = fn(doc: &mut Document, page: u32, at: (f64, f64), k: f64, above: u32) -> Result<Built, Problem>;

/// A group a rule builds where a drop of a master would place the master (beside): `shape.drop` of the master places no shape of it, but the group
/// `build` makes, which has no master. The window draws such a master's tile from its own figure and never builds the group for it, and a sweep that drops every master passes it
/// over, as it passes a report master over.
pub(crate) struct BuiltGroup {
    /// The word `stencil.list` and the drop's answer say under `built`.
    pub id: &'static str,
    /// Builds the group ([`BuildGroup`]).
    pub build: BuildGroup,
}

/// What a [`BuiltGroup`] made.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Built {
    /// The group's `ID`.
    pub id: u32,
    /// The highest `ID` it gave.
    pub highest: u32,
    /// The group's size in paper inches.
    pub width: f64,
    pub height: f64,
}

/// The finisher of a family (see [`Family::finish`]) and the local changes of a membership ([`Context::instance`]).
pub(crate) type ShapeChange = fn(&MasterSpec, Units, &mut Shape);

/// What one batch of stencils registers. A family module exports `pub(super) static FAMILY: Family`, writing the parts it has and `..Family::EMPTY` for the rest.
pub(crate) struct Family {
    /// The family's stencils, listed after the stencils of the first batches, in the order of [`FAMILIES`] and then of this list. They are closed in a new session ([`StencilSpec::closed`]).
    pub stencils: &'static [StencilSpec],
    /// `(stencil id, display name)` of the stencils of the family: a child table of the one names API (`names.rs`, [`super::names::in_table`]).
    pub stencil_names: &'static [(&'static str, &'static str)],
    /// `(master id, display name)` of the masters the family adds, new masters of a stencil of the first batches included.
    pub master_names: &'static [(&'static str, &'static str)],
    /// `(title, stencil id)`: a former or reference title a command also takes for the stencil. Input only: no listing, search or saved data holds it, and a title two
    /// stencils are given names neither.
    pub stencil_aliases: &'static [(&'static str, &'static str)],
    /// The More Shapes folders the family adds, each a [`Folder`] of its own with a parent where it stands inside one (`tree.rs` holds those of the first batches).
    pub folders: &'static [&'static Folder],
    /// `(stencil id, series)` of each new stencil: the first number of its masters' identities.
    pub series: &'static [(&'static str, u16)],
    /// What is known of masters, by identity `(series, ordinal)`, of any stencil (a master of the first batches included).
    pub catalog: &'static [((u16, u16), &'static Catalog)],
    /// Names a master is also found by ([`Alias`]).
    pub aliases: &'static [Alias],
    /// The search words of a master by its id, `""` for none. They are read before the words of `keywords.rs`.
    pub keywords: fn(&str) -> &'static str,
    /// Changes the shape of every master the family owns (a master of its stencils, or one its `catalog` names) when it is built, after the dress and the catalogue's rows and **before the
    /// units of its texts and the settling of its formulas**: geometry, connection points, `Controls`, `User` and `Actions` rows, locks, style cells and members (`kind` `Group` and each
    /// member's frame cells). A formula is given with no cached value, and the build settles it. The build then cuts the shape to the caps of a master (`caps_problem`). A master whose finisher
    /// makes members drops as a group. The window's drop preview and a listing's `connection_points` read the descriptor ([`MasterSpec`]), so a finisher keeps their count.
    pub finish: Option<ShapeChange>,
    /// `(master id, group)`: the masters of the family whose drop places a group a rule builds in place of the master ([`BuiltGroup`]).
    pub built: &'static [(&'static str, &'static BuiltGroup)],
}

fn no_words(_: &str) -> &'static str {
    ""
}

impl Family {
    /// A family that registers nothing: the base of a family's table.
    pub(crate) const EMPTY: Family = Family {
        stencils: &[],
        stencil_names: &[],
        stencil_aliases: &[],
        master_names: &[],
        folders: &[],
        series: &[],
        catalog: &[],
        aliases: &[],
        keywords: no_words,
        finish: None,
        built: &[],
    };
}

/// Every family a program without the tables has: what the basic set needs of two.
#[cfg(not(feature = "stencil-tables"))]
pub(super) static FAMILIES: &[&Family] = &[&family_flowchart::FAMILY, &family_general::FAMILY];

/// Every family, in the order their stencils are listed. **A new family** is a module of its own that exports `FAMILY`, its `mod` line in `stencil.rs` and its entry here, both under
/// the feature `stencil-tables`.
#[cfg(feature = "stencil-tables")]
pub(super) static FAMILIES: &[&Family] = &[
    &family_flowchart::FAMILY,
    &family_workflow::FAMILY,
    &family_extras::FAMILY,
    &family_general::FAMILY,
    &super::embellishments::FAMILY,
    &family_business_process::FAMILY,
    &family_business_org::FAMILY,
    &family_software_systems::FAMILY,
    &family_software_notation::FAMILY,
    &family_business_visual::FAMILY,
    &family_schedule::FAMILY,
    &family_network::FAMILY,
    &family_maps_building::FAMILY,
    &family_engineering_process::FAMILY,
    &family_engineering_electrical::FAMILY,
    &family_icons::FAMILY,
    &family_wireframe::FAMILY,
    &family_maps_site::FAMILY,
    &family_maps_services::FAMILY,
    &family_galleries::FAMILY,
    &family_software_icons::FAMILY,
    &family_cloud::FAMILY,
    &family_drawing_aids::FAMILY,
    &family_infographics::FAMILY,
    &family_kubernetes::FAMILY,
    &family_garden::FAMILY,
    &family_residential::FAMILY,
];

/// A name a master is also found by (ours): an imported or former display name, or a former id. A drop, a lookup and the saved Quick Shapes take it, and the master a drawing
/// holds is never changed by it. The order of a lookup is the ids and names of the masters that are shown, then the aliases, then the hidden masters.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Alias {
    /// What the caller writes, compared as an id or a name is (letter case aside, a space and a hyphen as an underscore).
    pub key: &'static str,
    /// The id of the master it means.
    pub master: &'static str,
    /// The one stencil the alias holds in (a master that moved: found where it was); `None` everywhere.
    pub stencil: Option<&'static str>,
    /// Whether a search reads the key as words of the master (a name is, an id is not).
    pub searched: bool,
}

impl Alias {
    /// An imported or former display name.
    pub(crate) const fn name(key: &'static str, master: &'static str) -> Alias {
        Alias { key, master, stencil: None, searched: true }
    }

    /// A former or additional id.
    pub(crate) const fn id(key: &'static str, master: &'static str) -> Alias {
        Alias { key, master, stencil: None, searched: false }
    }

    /// The alias held in the stencil `stencil` only.
    pub(crate) const fn in_stencil(self, stencil: &'static str) -> Alias {
        Alias { stencil: Some(stencil), ..self }
    }
}

/// One master of a stencil's listing ([`StencilSpec::members`]): a master of its own or one another stencil defines.
#[derive(Clone, Copy)]
pub(crate) struct Member {
    /// The id of the master.
    pub id: &'static str,
    /// What differs in this stencil.
    pub context: Option<&'static Context>,
}

impl Member {
    /// The master `id` as it is.
    pub(crate) const fn of(id: &'static str) -> Member {
        Member { id, context: None }
    }

    /// The master `id`, with what differs in this stencil.
    pub(crate) const fn with(id: &'static str, context: &'static Context) -> Member {
        Member { id, context: Some(context) }
    }
}

/// What differs for a master in one stencil that lists it (ours). The master a drawing holds is the one definition's; what differs is written on the **instance** a drop from this
/// stencil makes.
#[derive(Clone, Copy)]
pub(crate) struct Context {
    /// The layers a drop from this stencil puts the shape on, where they differ from the master's.
    pub layers: Option<&'static [&'static str]>,
    /// The sizes this stencil's sources give, where they differ: a listing of this stencil says them.
    pub sizes: Option<Sizes>,
    /// What no source says of the master in this stencil.
    pub unknown: &'static [&'static str],
    /// The cells the instance holds of its own: style, handles, locks, ends or size. It is called with the units of the page, after the drop: a length it writes on a page beyond the range of
    /// eight it multiplies by the shape's `DropOnPageScale` itself.
    pub instance: Option<ShapeChange>,
}

impl Context {
    /// A context that changes nothing: the base of a table.
    pub(crate) const NONE: Context = Context { layers: None, sizes: None, unknown: &[], instance: None };
}
