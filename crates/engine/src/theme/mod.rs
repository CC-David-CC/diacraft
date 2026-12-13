//! Themes: the themes DiaCraft ships, and applying one to a page or to every page, with its variants.
//!
//! * [`catalogue`]: five themes of our own (**originals**, `docs/provenance.md`), each with four colour variants and four style variants, as
//!   definitions (`diacraft_vsdx::ThemeDef`) that `diacraft_vsdx::theme_part_bytes` makes into theme parts (`kit.rs` holds the lists they are
//!   made of).
//! * [`schemes`]: the effect and connector schemes the Variants menu offers, as data (`schemes.rs`): those of the five themes, and twelve of our own that are no themes
//!   (`scheme_catalogue.rs`). A page that takes a colour set, or the lists of a scheme, that its theme part does not carry is kept in a copy of that part (`composite.rs`), and [`scheme_sample`]
//!   makes the small drawing a menu's tile of a scheme shows (`sample.rs`).
//! * [`color_sets`]: the 24 theme colour sets, palettes of our own that give a page colours and keep the formats and fonts of its theme (`color_sets.rs`).
//! * [`custom`]: the custom colour sets of a drawing, each a hidden master and a theme part numbered 65535 (`custom.rs`).
//! * [`apply`]: a theme or "no theme" to pages, and a variant: the theme's part joins the drawing, the page's seven selector cells are written,
//!   the shapes follow the `Theme` style ([`style`]), and the page is worked out again (`apply.rs` says what, and why the whole page). **A shape that stands for a shape of a
//!   master follows the style through its master** (`masters.rs`): the master's shape is linked and the instance keeps no link of its own.
//! * The commands are in `cmd/theme.rs`: `theme.list`, `theme.apply`, `theme.variant`, `theme.color_set`, `theme.effects`, `theme.connectors`, `theme.embellishment`,
//!   `theme.apply_to_new_shapes` and the four `theme.colors_*` commands of the custom sets; `shape.allow_themes` ([`allow`]: Allow Themes, which pins a shape to the theme it shows)
//!   and `shape.remove_theme` ([`remove`]: Remove Theme, which takes the theme off the shapes selected until a theme or variant is chosen for the page again).
//!
//! **Quick Styles** (`formatting/quick.rs`): `shape.quick_style` picks an entry of the theme's lists and a colour for chosen shapes, and
//! `shape.quick_styles` lists the gallery.
//!
//! **What this does not do** (and what a later task could): swapping the fonts of one theme for another's (the colours alone are the colour sets, and the effects and
//! connectors the schemes). A shape put on a page that has a theme follows it in the same undo step while the person's Apply Theme to New Shapes
//! is on, and keeps its own look while it is off ([`new_shapes`]).

mod allow;
mod apply;
mod catalogue;
mod color_sets;
mod composite;
mod custom;
mod kit;
mod masters;
mod new_colours;
mod palette;
mod preview;
mod remove;
mod sample;
mod scheme_catalogue;
mod schemes;
mod style;

pub use allow::{Allowed, set_allowed, themes_allowed};
pub(crate) use apply::recalculate_after_styles;
pub use apply::{
    Applied, Choice, EMBELLISHMENT_LEVELS, FollowWork, MAX_FOLLOWED_SHAPES, MAX_THEMED_SHAPES, SELECTORS, Selection, apply, apply_within,
    embellishment_of, follow_page_theme, follow_page_theme_all, follow_page_theme_refs, follow_work, new_shapes, reads_theme_style,
    reset_follow_work, selection_of, set_embellishment, set_scheme, set_scheme_within, set_variants, set_variants_within,
};
pub use catalogue::{CatalogueTheme, VARIANT_NAMES, by_scheme, catalogue, find};
pub use color_sets::{ColorSet, FIRST_COLOR_SET_SCHEME, color_set_by_scheme, color_sets, find_color_set};
pub use composite::ListKind;
pub use custom::{
    CUSTOM_PREFIX, CUSTOM_SCHEME, CustomSet, Edited, MAX_CUSTOM_SETS, MAX_SET_NAME_CHARS, SetEdit, add_set, check_set_name, custom_sets, delete_set,
    duplicate_set, edit_set, find_custom_set, has_custom_set, name_taken, pages_missing_their_set, set_of_page,
};
pub use palette::{
    COLUMNS, Column, MAX_TINT, PICK_PREFIX, Palette, STANDARD_COLOURS, Swatch, ThemePick, ThemeSlot, colour_name, colours, evaluate_colour_formulas,
    evaluate_picks, pick_colour, shade_label, shades,
};
pub use preview::{MAX_PREVIEW_SHAPES, PREVIEW_STEPS, Preview, PreviewChoice, Request as PreviewRequest, preview};
pub use remove::{REMOVED_CELLS, Removed, can_remove_theme, remove_theme};
pub use sample::scheme_sample;
pub(crate) use schemes::theme_refusal;
pub use schemes::{OfferedScheme, find_scheme, offered_schemes};
#[cfg(feature = "stencil-tables")]
pub(crate) use style::selection_numbers;
pub use style::{Base, DEFAULT_GRAPHIC_STYLE_NAME, THEME_STYLE_NAME, default_graphic_style_id, theme_style_id};
