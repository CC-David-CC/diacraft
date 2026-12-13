//! DiaCraft fonts: the font database, the stand-ins for names the machine lacks, what a layout reads from a face (advances,
//! raised and lowered letters, the lines it recommends, outlines) and OpenType shaping.
//!
//! **Where faces come from, in the order a name is searched:** faces a caller adds at run time ([`FontDb::add_font_data`]), the
//! craft-fonts faces built into the binary when `CRAFT_FONTS_DIR` named a checkout at build time, the faces installed on the
//! machine, and last the bundled Hack and Ubuntu Light, which are always there, DejaVu Sans in Regular and Bold
//! ([`DEJAVU_SANS_FAMILY`]), which every build carries too, and on a desktop build the handwriting face ([`HANDWRITING_FAMILY`]),
//! which draws only where it is named or where nothing else has a letter. A name nothing has gets a stand-in ([`standin`]), so
//! [`FontDb::pick`] always returns a face. No Microsoft face is bundled, and the crate builds, tests and runs with none of the
//! optional sources.
//!
//! **The web build:** reading the machine's font folders is behind one seam, `system`, which does nothing on `wasm32`; a browser
//! shell hands in font bytes through [`FontDb::add_font_data`]. Nothing else here touches the file system.
//!
//! **Hostile input:** font files and names come from the machine and from drawings. Every table read is bounds-checked by `skrifa`
//! and `harfrust`, a face that doesn't parse is skipped once, names are capped in characters, a glyph is capped in path elements and in
//! the size of a point, and the sizes and counts a font file or a font folder can make us read are limited in `catalog` and `system`.
//! A damaged face never fails a lookup.
//!
//! **The font reader:** a face holds one `skrifa::Font`, which `harfrust` shapes and everything else here reads, and draws its outlines
//! through a `skrifa::ScalerFont`. No type of either crate is in this crate's API.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

mod catalog;
mod db;
mod face;
pub mod script;
pub mod standin;
mod system;
pub mod work;

#[cfg(feature = "test-support")]
pub mod synth;

pub use catalog::{Hint, Origin};
pub use db::{AddReport, Cover, CoverStep, CoverTrace, FontDb, FontStyle, MatchKind, Resolved, Verdict, is_ignorable};
pub use face::{Face, MAX_LISTED_TABLES, Outline, ScriptBox, ShapeParams, ShapedGlyph, Stroke};
pub use kurbo::BezPath;
pub use script::{FontSlot, ScriptTag};
pub use standin::GenericClass;
pub use system::{font_dirs, xdg_font_dirs};

/// The family name of the handwriting face DiaCraft carries: Caveat, under the SIL Open Font
/// License, the upstream file unchanged (`faces/handwriting/`). A desktop build holds it among the bundled faces, so
/// [`FontDb::families`] lists it and [`FontDb::resolve`] finds it by this name. The web module does not carry it: a browser shell
/// fetches the file and hands it in with [`FontDb::add_font_data`]. A search for a face that has a letter the named faces lack looks at
/// it after every other face.
pub const HANDWRITING_FAMILY: &str = "Caveat";

/// The family name of the sans face DiaCraft's own themes name (Inkstone's and Fernwood's text, `engine/src/theme/catalogue.rs`):
/// DejaVu Sans, release 2.37, the upstream files unchanged (`faces/dejavu/`), under the DejaVu fonts licence (the Bitstream Vera
/// licence, public domain changes and the Arev fonts licence; `faces/dejavu/LICENSE`). **Every build carries its Regular and its
/// Bold, the web module too** (owner ruling of 2026-12-09), so a drawing in those themes is measured and broken
/// into lines alike on every machine and in the browser. A face of this name the machine has comes first, as an installed face does.
pub const DEJAVU_SANS_FAMILY: &str = "DejaVu Sans";

/// The two DejaVu Sans faces every build carries: Regular, then Bold ([`DEJAVU_SANS_FAMILY`]).
pub(crate) static DEJAVU_SANS_FACES: [&[u8]; 2] =
    [include_bytes!("../faces/dejavu/DejaVuSans.ttf"), include_bytes!("../faces/dejavu/DejaVuSans-Bold.ttf")];

/// Is `face` one of the two DejaVu Sans faces every build carries ([`DEJAVU_SANS_FAMILY`]), and not a face of that name the machine has?
/// The window takes its interface faces and its faces for Arabic and Hebrew from the machine alone (`ui-egui/src/fonts.rs`), as it did
/// before the faces were carried: the carried ones are for a drawing's words.
pub fn is_carried_dejavu_sans(face: &Face) -> bool {
    let data = face.data();
    DEJAVU_SANS_FACES.iter().any(|bytes| bytes.as_ptr() == data.as_ptr() && bytes.len() == data.len())
}

/// A face from the optional craft-fonts build input (empty unless `CRAFT_FONTS_DIR` was set when building: see `build.rs`).
pub(crate) struct CraftFont {
    pub family: &'static str,
    pub style: &'static str,
    #[allow(dead_code)] // Kept for a later script-aware fallback; the list comes from the manifest.
    pub scripts: &'static [&'static str],
    pub bytes: &'static [u8],
}

include!(concat!(env!("OUT_DIR"), "/craft_fonts.rs"));
// `HANDWRITING_FACE`: the handwriting face's bytes, or none on `wasm32` (see `build.rs`).
include!(concat!(env!("OUT_DIR"), "/handwriting.rs"));

/// How many faces the build embedded from craft-fonts: 0 unless `CRAFT_FONTS_DIR` was set when this crate was built.
pub fn craft_font_count() -> usize {
    CRAFT_FONTS.len()
}
