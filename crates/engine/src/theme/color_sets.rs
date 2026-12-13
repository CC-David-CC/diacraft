//! The theme colour sets: 24 palettes of DiaCraft's own, one row of the release's two approved palette boards each, which `theme.color_set` gives to pages.
//!
//! **A colour set is not a theme.** A theme (`catalogue.rs`) gives a page its formats and fonts and its colours; a set gives it colours only. Each set is nevertheless held as a
//! theme part ([`CatalogueTheme`]) of its own, because that is what a drawing can keep and every reader knows: its five components carry one number, 1101 to 1124, far from
//! the themes' 1001 to 1005 and the 33 to 60 of the samples' parts. What a page takes of it is `apply.rs`'s: on a themed page the
//! colour scheme alone, spliced into a copy of the page's theme part (`composite.rs`), and on a page with no theme the whole part, whose formats are the plain ones of
//! Fernwood and whose face is Liberation Sans.
//!
//! **The roles**. A strip has ten colours and a theme part twelve slots: the six accents are `accent1` to `accent6`; `dk1` is the text on light, `lt1` the
//! light background, `dk2` the dark background, `lt2` the text on dark, and the theme's background the light background. The boards give no link colour, so the two link slots
//! take the two accents that read best on the light background ([`link_colours`]): no colour is invented.
//!
//! **Originals** (`docs/design/decorative-sets/0.2.6/palette-implementation.md`): the names, the values and the motif of each set are those of DiaCraft's own art handoff, typed
//! here as numbers. Nothing of another application's theme or palette was looked up or copied. The landscape that a set's name tells is the window's (`ui-egui`).

use std::sync::OnceLock;

use diacraft_color::Rgba;

use super::catalogue::{CatalogueTheme, PLAIN, Recipe, build, rgb};
use crate::formatting::Rgb;

/// The number of the first set's theme part; the sets' numbers run from it in the order of the boards.
pub const FIRST_COLOR_SET_SCHEME: u32 = 1101;

/// One strip of the palette boards: a name, what its landscape shows, six accents, the light and the dark background and the text that goes on each (as 0xRRGGBB).
struct Strip {
    id: &'static str,
    name: &'static str,
    motif: &'static str,
    accents: [u32; 6],
    light: u32,
    dark: u32,
    on_light: u32,
    on_dark: u32,
}

/// The 24 strips: `palettes-01` then `palettes-02`, each left to right and top to bottom.
#[rustfmt::skip]
const RECIPES: [Strip; 24] = [
    Strip { id: "brine_ledger", name: "Brine Ledger", motif: "A tidal pool and three ripples.",
        accents: [0x007A8C, 0x304F59, 0x76ACA7, 0xE3B47D, 0xB7664E, 0x77865C], light: 0xF4EFE3, dark: 0x182F34, on_light: 0x132A2D, on_dark: 0xF7F0DF },
    Strip { id: "fennel_bank", name: "Fennel Bank", motif: "Reeds rising from two flat marsh islands.",
        accents: [0x536D46, 0x93A553, 0xD7AD54, 0xA66845, 0x638489, 0x344F55], light: 0xF3F1DF, dark: 0x253126, on_light: 0x252D20, on_dark: 0xF4F2DF },
    Strip { id: "copper_flake", name: "Copper Flake", motif: "A triangular ridge with a low circular sun.",
        accents: [0xA1543B, 0xCA875A, 0xD4AC66, 0x486E72, 0x8D9990, 0x5C4450], light: 0xF5EADF, dark: 0x342825, on_light: 0x30231F, on_dark: 0xFAEDE2 },
    Strip { id: "rain_quire", name: "Rain Quire", motif: "Three rain bands over stepped hills.",
        accents: [0x4D638A, 0x8199AC, 0xBEBED0, 0x836286, 0xC78868, 0x50665F], light: 0xF0EEF2, dark: 0x27293C, on_light: 0x242735, on_dark: 0xF4F1F7 },
    Strip { id: "dune_lichen", name: "Dune Lichen", motif: "Overlapping dunes and one disk.",
        accents: [0x857443, 0xB49D5D, 0xC47751, 0x72856C, 0x487986, 0x554D42], light: 0xF5EEDA, dark: 0x363228, on_light: 0x342D23, on_dark: 0xF8F1DC },
    Strip { id: "cove_amethyst", name: "Cove Amethyst", motif: "Angular cove and a purple moon.",
        accents: [0x675381, 0x9A7B9F, 0xCB9A94, 0x639393, 0x3F7179, 0xB8A459], light: 0xF2EAF0, dark: 0x30283B, on_light: 0x2D2233, on_dark: 0xF9F0F7 },
    Strip { id: "blue_moraine", name: "Blue Moraine", motif: "A blocklike ice ridge above a lake.",
        accents: [0x355A78, 0x5E8596, 0x90A79F, 0xAEA576, 0xC57D54, 0x776A80], light: 0xE9EFF1, dark: 0x1F303D, on_light: 0x1F2B34, on_dark: 0xF0F5F3 },
    Strip { id: "willow_ash", name: "Willow Ash", motif: "Three pointed leaf silhouettes.",
        accents: [0x63715C, 0x89967A, 0xAA936D, 0xBD7051, 0x596B83, 0x775D5C], light: 0xF0EEE5, dark: 0x2C332D, on_light: 0x2C302A, on_dark: 0xF6F2E6 },
    Strip { id: "madder_creek", name: "Madder Creek", motif: "A rose-colored river in two flanking banks.",
        accents: [0x994F58, 0xC47975, 0xD4A66A, 0x647B72, 0x3E737D, 0x534B65], light: 0xF6ECE4, dark: 0x38272C, on_light: 0x322329, on_dark: 0xFBF0E7 },
    Strip { id: "kelp_lantern", name: "Kelp Lantern", motif: "A tapered pier with one warm round sun.",
        accents: [0x176C6B, 0x468F79, 0x84A66F, 0xDFAB50, 0xBA7554, 0x566181], light: 0xEAF0E2, dark: 0x1D3431, on_light: 0x1F2D29, on_dark: 0xF0F6E8 },
    Strip { id: "shale_page", name: "Shale Page", motif: "Three layers of fractured horizontal slate.",
        accents: [0x495667, 0x75808C, 0x9EABAA, 0xCE9F76, 0x9D6266, 0x73794F], light: 0xF1EFEA, dark: 0x282E36, on_light: 0x252C32, on_dark: 0xF6F3EF },
    Strip { id: "saffron_inlet", name: "Saffron Inlet", motif: "One ochre wedge of hillside descending to the sea.",
        accents: [0xA46B28, 0xC79037, 0xE0B770, 0x486F74, 0x668C8C, 0x7B596D], light: 0xF7EEDE, dark: 0x3B3025, on_light: 0x32291F, on_dark: 0xFAF3DF },
    Strip { id: "night_reed", name: "Night Reed", motif: "A low dark marshland with three reed blades.",
        accents: [0x365856, 0x5C8074, 0x91A48A, 0xD2A357, 0x9B6566, 0x5C5D7F], light: 0xECF0E6, dark: 0x1B2B2B, on_light: 0x1F2B29, on_dark: 0xF1F3E7 },
    Strip { id: "ice_quill", name: "Ice Quill", motif: "A triangular shard and two snow shelves.",
        accents: [0x3F7893, 0x71A1AE, 0xABC8C3, 0x9D83A4, 0xB67E69, 0x67718C], light: 0xEDF3F2, dark: 0x21343C, on_light: 0x203039, on_dark: 0xF4FAF7 },
    Strip { id: "ember_folio", name: "Ember Folio", motif: "Two ember colored folded parallelograms.",
        accents: [0x9F4D36, 0xCD6945, 0xDEA45E, 0x647457, 0x3F657A, 0x795F74], light: 0xF6EBDD, dark: 0x372724, on_light: 0x30221E, on_dark: 0xF9F0DF },
    Strip { id: "sedge_current", name: "Sedge Current", motif: "Long horizontal river and an island of reeds.",
        accents: [0x527A68, 0x739B85, 0x9BB892, 0xBCA464, 0x9A694E, 0x536C83], light: 0xECF0E4, dark: 0x24362E, on_light: 0x233128, on_dark: 0xF3F6E8 },
    Strip { id: "gull_indigo", name: "Gull Indigo", motif: "A shallow indigo ridge and two open chevrons in the sky.",
        accents: [0x545E8B, 0x7A83AC, 0xA0A5C0, 0xC18179, 0xB1A668, 0x5B8785], light: 0xEFEDF4, dark: 0x292D43, on_light: 0x272A3A, on_dark: 0xF5F2F8 },
    Strip { id: "ochre_pier", name: "Ochre Pier", motif: "A low pier made of rectangles on three posts.",
        accents: [0x98723E, 0xC0955D, 0xD7B786, 0x497577, 0x789484, 0x865E66], light: 0xF6F0E2, dark: 0x382F25, on_light: 0x30291F, on_dark: 0xFBF3E4 },
    Strip { id: "plum_tidemark", name: "Plum Tidemark", motif: "Overlapping plum waves and one circular moon.",
        accents: [0x78516C, 0xA06D82, 0xC99A91, 0x698981, 0x446B75, 0xB19E64], light: 0xF4EBEE, dark: 0x362835, on_light: 0x30232B, on_dark: 0xF9EFF2 },
    Strip { id: "stone_orchard", name: "Stone Orchard", motif: "Three geometric tree crowns over a slab.",
        accents: [0x616A69, 0x8D9485, 0xAAB18C, 0xA78262, 0xB46756, 0x4E7080], light: 0xF0EFE6, dark: 0x2C3333, on_light: 0x28302F, on_dark: 0xF6F4E8 },
    Strip { id: "muslin_harbor", name: "Muslin Harbor", motif: "A paper-fold sail above a quiet horizon.",
        accents: [0x837764, 0xB4A085, 0xD2B998, 0x5A8583, 0x526D8A, 0xA36756], light: 0xF6F0E7, dark: 0x38342F, on_light: 0x302C27, on_dark: 0xFCF6EB },
    Strip { id: "frost_moss", name: "Frost Moss", motif: "Two flat mist banks with a moss-covered rock.",
        accents: [0x557F76, 0x7CA197, 0xA6BFB1, 0x8A96AD, 0xAD796A, 0xB99F64], light: 0xECF2EC, dark: 0x263734, on_light: 0x22312D, on_dark: 0xF3F8F0 },
    Strip { id: "shell_kiln", name: "Shell Kiln", motif: "A terracotta arc beside a pale disk.",
        accents: [0xA55D52, 0xC77D67, 0xDFA48B, 0x6F8E8B, 0x435D70, 0x90805A], light: 0xF7EEE5, dark: 0x3B2A28, on_light: 0x352720, on_dark: 0xFBEFE4 },
    Strip { id: "lantern_sound", name: "Lantern Sound", motif: "A dark horizon, a tall teal post and one ochre sun.",
        accents: [0x1B7580, 0x4D969C, 0x83B9AC, 0xDAB366, 0xC78155, 0x696180], light: 0xEDF1E8, dark: 0x20363B, on_light: 0x233034, on_dark: 0xF5F6E9 },
];

/// A colour set of the catalogue: the theme part it is and what its landscape shows.
#[derive(Debug)]
pub struct ColorSet {
    /// The part, with the id (lower case and underscores) and the name of the set. Its number is the colour scheme a page's `ColorSchemeIndex` selects, and its colour scheme is what a
    /// themed page's copy of its theme part takes.
    pub theme: CatalogueTheme,
    /// What the set's landscape shows, one sentence.
    pub motif: &'static str,
}

impl ColorSet {
    /// The id `theme.color_set` takes.
    pub fn id(&self) -> &'static str {
        self.theme.id
    }

    /// The name a list shows.
    pub fn name(&self) -> &'static str {
        self.theme.name
    }

    /// The number the set's part carries in all five components.
    pub fn scheme(&self) -> u32 {
        self.theme.scheme()
    }

    /// The six accents, in order.
    pub fn accents(&self) -> [Rgb; 6] {
        let c = self.theme.colours();
        [c[4], c[5], c[6], c[7], c[8], c[9]].map(plain)
    }

    /// The light background (`lt1`).
    pub fn light_background(&self) -> Rgb {
        plain(self.theme.colours()[1])
    }

    /// The dark background (`dk2`).
    pub fn dark_background(&self) -> Rgb {
        plain(self.theme.colours()[2])
    }

    /// The text that goes on the light background (`dk1`).
    pub fn text_on_light(&self) -> Rgb {
        plain(self.theme.colours()[0])
    }

    /// The text that goes on the dark background (`lt2`).
    pub fn text_on_dark(&self) -> Rgb {
        plain(self.theme.colours()[3])
    }

    /// The colour of a hyperlink and of a followed one.
    pub fn link_colours(&self) -> (Rgb, Rgb) {
        (plain(self.theme.colours()[10]), plain(self.theme.colours()[11]))
    }
}

/// A part's colour, which is never see-through, as the engine shows colours to a window.
fn plain(c: Rgba) -> Rgb {
    Rgb(c.r, c.g, c.b)
}

/// The colours of the hyperlink and the followed hyperlink of a set: the two accents with the highest contrast against the light background, the first the best, ties in
/// the accents' order (a stable sort).
fn link_colours(accents: [u32; 6], light: u32) -> (u32, u32) {
    let mut best = accents;
    best.sort_by(|a, b| rgb(*b).contrast(rgb(light)).total_cmp(&rgb(*a).contrast(rgb(light))));
    let [first, second, ..] = best;
    (first, second)
}

fn make(at: usize, strip: &Strip) -> Option<ColorSet> {
    let [a1, a2, a3, a4, a5, a6] = strip.accents;
    let (link, followed) = link_colours(strip.accents, strip.light);
    let recipe = Recipe {
        id: strip.id,
        name: strip.name,
        scheme: FIRST_COLOR_SET_SCHEME.checked_add(u32::try_from(at).ok()?)?,
        colours: [strip.on_light, strip.light, strip.dark, strip.on_dark, a1, a2, a3, a4, a5, a6, link, followed],
        background: strip.light,
        major: "Liberation Sans",
        minor: "Liberation Sans",
        look: PLAIN,
    };
    Some(ColorSet { theme: build(&recipe)?, motif: strip.motif })
}

/// The colour sets, in the order the Colors menu lists them. Made once.
pub fn color_sets() -> &'static [ColorSet] {
    static SETS: OnceLock<Vec<ColorSet>> = OnceLock::new();
    SETS.get_or_init(|| RECIPES.iter().enumerate().filter_map(|(at, strip)| make(at, strip)).collect())
}

/// The set with this id (`brine_ledger`), matched without regard to case.
pub fn find_color_set(id: &str) -> Option<&'static ColorSet> {
    color_sets().iter().find(|s| s.id().eq_ignore_ascii_case(id))
}

/// The set whose number a `ColorSchemeIndex` of `scheme` selects.
pub fn color_set_by_scheme(scheme: u32) -> Option<&'static ColorSet> {
    color_sets().iter().find(|s| s.scheme() == scheme)
}
