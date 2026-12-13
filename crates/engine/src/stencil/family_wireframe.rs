//! The family of the wireframe stencils (`/`): the desktop window parts of the Software folder (Dialogs, Toolbars, Controls, ids `ui-`) and the website and
//! mobile wireframes of the Wireframe folder (Web Containers, Web Controls, Web Media, Web Navigation, Web Text and Annotations, Mobile Cards and Containers, Mobile Controls, Mobile Media,
//! Mobile Navigation, Mobile Text and Annotations, ids `wireframe-`), series 780 to 792, 218 masters. Every figure is DiaCraft's own, drawn in code in a neutral wireframe style from the
//! words of its spec (M18) by this family's finisher (`look.rs`); the observed facts are in each module's `facts.rs`, its descriptors in its `masters.rs`, and what the catalogue knows of each
//! master in `tables.rs`.
//!
//! * (ours, each spec's R8): the desktop stencils' Quick Shapes are the masters the reference shows above its divider, in its order; a Wireframe stencil, whose divider was not
//!   seen, keeps every master above it.
//! * (each spec's R4): the desktop stencils keep the reference's order (the window's build order); the Wireframe stencils list their masters by name.

use diacraft_doc::Shape;

use super::family::Family;
use super::meta::Units;
use super::{MasterSpec, StencilSpec, names, tree};
use look::{Draw, Wf};

pub(super) mod kit;
pub(super) mod look;
pub(super) mod tables;

pub(super) mod containers;
pub(super) mod controls;
pub(super) mod dates;
pub(super) mod desktop;
pub(super) mod media;
pub(super) mod navigation;
pub(super) mod text;

macro_rules! stencil_modules {
    ($($name:ident),* $(,)?) => {
        $(
            pub(super) mod $name {
                pub(in crate::stencil) mod facts;
                pub(in crate::stencil) mod masters;
            }
        )*
    };
}

stencil_modules!(
    dialogs,
    toolbars,
    controls_desktop,
    web_containers,
    web_controls,
    web_media,
    web_navigation,
    web_text,
    mobile_cards,
    mobile_controls,
    mobile_media,
    mobile_navigation,
    mobile_text,
);

#[cfg(test)]
mod tests;

const SOFTWARE: &tree::Folder = &tree::SOFTWARE_SOFTWARE;
const WIREFRAME: &tree::Folder = &tree::WIREFRAME;

/// A stencil of the family: its id, folder, masters and Quick Shapes.
const fn stencil(id: &'static str, folder: &'static tree::Folder, masters: &'static [MasterSpec], quick: &'static [&'static str]) -> StencilSpec {
    StencilSpec::closed(id, names::in_table(&tables::STENCIL_NAMES, id), folder, masters).quick(quick)
}

static STENCILS: [StencilSpec; 13] = [
    stencil("ui-dialogs", SOFTWARE, &dialogs::masters::MASTERS, &tables::QUICK_DIALOGS),
    stencil("ui-toolbars", SOFTWARE, &toolbars::masters::MASTERS, &tables::QUICK_TOOLBARS),
    stencil("ui-controls", SOFTWARE, &controls_desktop::masters::MASTERS, &tables::QUICK_CONTROLS_DESKTOP),
    stencil("wireframe-web-containers", WIREFRAME, &web_containers::masters::MASTERS, &tables::QUICK_WEB_CONTAINERS),
    stencil("wireframe-web-controls", WIREFRAME, &web_controls::masters::MASTERS, &tables::QUICK_WEB_CONTROLS),
    stencil("wireframe-web-media", WIREFRAME, &web_media::masters::MASTERS, &tables::QUICK_WEB_MEDIA),
    stencil("wireframe-web-navigation", WIREFRAME, &web_navigation::masters::MASTERS, &tables::QUICK_WEB_NAVIGATION),
    stencil("wireframe-web-text-and-annotations", WIREFRAME, &web_text::masters::MASTERS, &tables::QUICK_WEB_TEXT),
    stencil("wireframe-mobile-cards-and-containers", WIREFRAME, &mobile_cards::masters::MASTERS, &tables::QUICK_MOBILE_CARDS),
    stencil("wireframe-mobile-controls", WIREFRAME, &mobile_controls::masters::MASTERS, &tables::QUICK_MOBILE_CONTROLS),
    stencil("wireframe-mobile-media", WIREFRAME, &mobile_media::masters::MASTERS, &tables::QUICK_MOBILE_MEDIA),
    stencil("wireframe-mobile-navigation", WIREFRAME, &mobile_navigation::masters::MASTERS, &tables::QUICK_MOBILE_NAVIGATION),
    stencil("wireframe-mobile-text-and-annotations", WIREFRAME, &mobile_text::masters::MASTERS, &tables::QUICK_MOBILE_TEXT),
];

/// The observed facts and the drawing function of each stencil.
static FIGURES: [(&[Wf], Draw); 13] = [
    (&dialogs::facts::FACTS, desktop::draw),
    (&toolbars::facts::FACTS, desktop::draw),
    (&controls_desktop::facts::FACTS, desktop::draw),
    (&web_containers::facts::FACTS, containers::draw),
    (&web_controls::facts::FACTS, controls::draw),
    (&web_media::facts::FACTS, media::draw),
    (&web_navigation::facts::FACTS, navigation::draw),
    (&web_text::facts::FACTS, text::draw),
    (&mobile_cards::facts::FACTS, containers::draw),
    (&mobile_controls::facts::FACTS, controls::draw),
    (&mobile_media::facts::FACTS, media::draw),
    (&mobile_navigation::facts::FACTS, navigation::draw),
    (&mobile_text::facts::FACTS, text::draw),
];

/// The facts and the drawing function of master `id`; `None` for a master of another family.
fn figure_of(id: &str) -> Option<(&'static Wf, Draw)> {
    FIGURES.iter().find_map(|(facts, draw)| facts.iter().find(|s| s.facts.id == id).map(|s| (s, *draw)))
}

/// Every master of the family, with its facts, in DiaCraft's order.
#[cfg(test)]
pub(super) fn all() -> impl Iterator<Item = &'static Wf> {
    FIGURES.iter().flat_map(|(facts, _)| facts.iter())
}

/// Draws the figure of a master the family owns over its descriptor's placeholder.
fn finish(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    if let Some((wf, draw)) = figure_of(spec.id) {
        look::finish(wf, draw, units, shape);
    }
}

pub(super) static FAMILY: Family = Family {
    stencils: &STENCILS,
    stencil_names: &tables::STENCIL_NAMES,
    master_names: &tables::MASTER_NAMES,
    series: &[
        ("ui-dialogs", 780),
        ("ui-toolbars", 781),
        ("ui-controls", 782),
        ("wireframe-web-containers", 783),
        ("wireframe-web-controls", 784),
        ("wireframe-web-media", 785),
        ("wireframe-web-navigation", 786),
        ("wireframe-web-text-and-annotations", 787),
        ("wireframe-mobile-cards-and-containers", 788),
        ("wireframe-mobile-controls", 789),
        ("wireframe-mobile-media", 790),
        ("wireframe-mobile-navigation", 791),
        ("wireframe-mobile-text-and-annotations", 792),
    ],
    catalog: &tables::CATALOG,
    keywords: tables::words,
    finish: Some(finish),
    ..Family::EMPTY
};
