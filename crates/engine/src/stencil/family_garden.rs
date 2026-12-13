//! The family of the garden stencils: the stencil `garden-planning` ("Garden Planning", in Maps and Floor Plans), series 1060, with Raised Bed and the
//! Planting Key tile.
//!
//! * **Raised Bed** is DiaCraft's own top view of a bed: the soil, and the inner edge of the boards. Its size is what its Shape Data say (`BedLength`, `BedWidth`), its words show both, and a
//!   drop that a person makes asks for them (`Catalog::on_drop`). [`bed`] writes what the generic build does not.
//! * **Planting Key** is a tile only: its drop places the group that a rule builds (`draw::garden::key`), and the master's figure draws the tile.

mod bed;

use diacraft_doc::Shape;

use super::dress::{Dress, Role};
use super::family::{BuiltGroup, Family};
use super::meta::Catalog;
use super::{Flag, MasterSpec, More, Outline, OwnedPath, Seg, StencilSpec, TextBox, Units, fh, fw, names, tree};

const STENCIL: &str = "garden-planning";
const BED: &str = crate::draw::garden::BED_MASTER;
const KEY: &str = "garden-planning.planting-key";

static NAMES: [(&str, &str); 2] = [(BED, "Raised Bed"), (KEY, "Planting Key")];
static STENCIL_NAMES: [(&str, &str); 1] = [(STENCIL, "Garden Planning")];
static SERIES: [(&str, u16); 1] = [(STENCIL, 1060)];

/// The tile of the key, which a drop never makes: a card with two entries, each a ring and two lines for words.
fn key_figure() -> Vec<OwnedPath> {
    let path = |fill: bool, segs: Vec<Seg>| OwnedPath { fill, segs, no_show: Flag::Off, no_line: Flag::Off };
    let card = vec![
        Seg::Move(fw(0.0), fh(0.0)),
        Seg::Line(fw(1.0), fh(0.0)),
        Seg::Line(fw(1.0), fh(1.0)),
        Seg::Line(fw(0.0), fh(1.0)),
        Seg::Line(fw(0.0), fh(0.0)),
    ];
    let mut paths = vec![path(true, card)];
    for middle in [0.70, 0.30] {
        // A ring of two halves about (0.2, middle), 0.12 of the width to each side and 0.16 of the height up and down.
        let (left, right) = (fw(0.08), fw(0.32));
        paths.push(path(
            false,
            vec![
                Seg::Move(left, fh(middle)),
                Seg::Half { to: (right, fh(middle)), via: (fw(0.20), fh(middle + 0.16)), rx: fw(0.12), ry: fh(0.16) },
                Seg::Half { to: (left, fh(middle)), via: (fw(0.20), fh(middle - 0.16)), rx: fw(0.12), ry: fh(0.16) },
            ],
        ));
        paths.push(path(
            false,
            vec![
                Seg::Move(fw(0.40), fh(middle + 0.07)),
                Seg::Line(fw(0.90), fh(middle + 0.07)),
                Seg::Move(fw(0.40), fh(middle - 0.07)),
                Seg::Line(fw(0.72), fh(middle - 0.07)),
            ],
        ));
    }
    paths
}

static KEY_DRESS: Dress = Dress { fill: Some("RGB(255,255,255)"), role: Role::Pointless, ..Dress::NONE };
static BED_MORE: More = More { dress: Some(&bed::DRESS), hidden: false, brings: &[] };
static KEY_MORE: More = More { dress: Some(&KEY_DRESS), hidden: false, brings: &[] };

static MASTERS: [MasterSpec; 2] = [
    MasterSpec {
        id: BED,
        name: names::in_table(&NAMES, BED),
        width: bed::US_SIZE.0,
        height: bed::US_SIZE.1,
        identity: (1060, 1),
        outline: Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
        points: &[],
        more: &BED_MORE,
    },
    MasterSpec {
        id: KEY,
        name: names::in_table(&NAMES, KEY),
        width: 2.0,
        height: 1.5,
        identity: (1060, 2),
        outline: Outline::Code { build: key_figure, text: TextBox::FULL },
        points: &[],
        more: &KEY_MORE,
    },
];

static STENCILS: [StencilSpec; 1] = [StencilSpec::closed(STENCIL, names::in_table(&STENCIL_NAMES, STENCIL), &tree::MAPS, &MASTERS)];

static CATALOG: [((u16, u16), &Catalog); 1] = [((1060, 1), &bed::CATALOG)];

/// The drop of the tile builds the key.
static BUILT: [(&str, &BuiltGroup); 1] = [(KEY, &crate::draw::garden::key::PLANTING_KEY)];

/// The search words DiaCraft adds, by the master's id.
fn keywords(id: &str) -> &'static str {
    match id {
        BED => "garden planter box bed soil",
        KEY => "legend crops germination dates garden",
        _ => "",
    }
}

/// The finisher of the family: the bed's size, words and edge.
fn finish(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    if spec.id == BED {
        bed::finish(spec, units, shape);
    }
}

pub(super) static FAMILY: Family = Family {
    stencils: &STENCILS,
    stencil_names: &STENCIL_NAMES,
    master_names: &NAMES,
    series: &SERIES,
    catalog: &CATALOG,
    keywords,
    finish: Some(finish),
    built: &BUILT,
    ..Family::EMPTY
};

#[cfg(test)]
mod tests;
