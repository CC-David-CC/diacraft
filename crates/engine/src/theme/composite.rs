//! The part a page's theme is kept in when its colours, effects or connectors are another's:
//! **one part** under the page's `ThemeIndex` that carries what the page selects, each scheme under its own number.
//!
//! The part is a copy of the page's own theme part with the lists it lacks spliced into it (`diacraft_vsdx::compose_theme_part`) and, for a
//! colour set of DiaCraft's, the set's colour scheme (`compose_colour_scheme`), so that the typefaces, the variants and everything the reader
//! does not keep stay as the page's part has them. A copy the drawing holds already with the same five numbers is used as it is. Parts no page
//! selects stay in the drawing. A custom colour set keeps a part of its own (`custom.rs`).

use std::sync::Arc;

use diacraft_doc::{Document, SchemeId, Theme};
use diacraft_vsdx::{compose_colour_scheme, compose_theme_part, read_theme_part};

use super::apply::{Selection, add_theme_part};
use super::catalogue::by_scheme;
use super::color_sets::color_set_by_scheme;
use super::custom::is_custom;
use super::schemes::{OfferedScheme, scheme_by_number};
use crate::draw::Problem;

/// Which of a theme's two sets of lists a scheme command gives a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListKind {
    /// The lists of the effect scheme: `EffectSchemeIndex`.
    Effects,
    /// The lists of the connector scheme: `ConnectorSchemeIndex`.
    Connectors,
}

impl ListKind {
    fn id_of(self, theme: &Theme) -> u32 {
        match self {
            ListKind::Effects => number(theme.effect_scheme_id.as_ref()),
            ListKind::Connectors => number(theme.connector_scheme_id.as_ref()),
        }
    }
}

fn number(id: Option<&SchemeId>) -> u32 {
    id.map_or(0, |i| i.scheme_enum)
}

/// The numbers a part carries: the theme's, the colour, font, effect and connector schemes'.
fn numbers(t: &Theme) -> [u32; 5] {
    [&t.theme_scheme_id, &t.color_scheme_id, &t.font_scheme_id, &t.effect_scheme_id, &t.connector_scheme_id].map(|id| number(id.as_ref()))
}

/// The lists of `kind` the copy takes from another part: none where the page's part carries the number wanted already. The scheme the command
/// names gives its own. The other set of lists, which the page keeps, comes from the part the page reads it from now (the first that carries its
/// number, as `calc` picks it), else from the scheme of that number.
fn donor(doc: &Document, base: &Theme, kind: ListKind, wanted: u32, chosen: Option<&OfferedScheme>) -> Option<Arc<[u8]>> {
    if kind.id_of(base) == wanted {
        return None;
    }
    match chosen {
        Some(scheme) => Some(Arc::clone(&scheme.part)),
        None => doc
            .themes
            .iter()
            .find(|t| kind.id_of(t) == wanted)
            .map(|t| Arc::clone(&t.bytes))
            .or_else(|| scheme_by_number(wanted).map(|s| Arc::clone(&s.part))),
    }
}

/// The part the colour scheme of the copy is taken from, for a page that selects the colours `wanted`: none where the page's part carries them, and
/// none for a number that is no colour set of DiaCraft's (a custom set has a part of its own, and another number's colours stay where they are).
/// It is the part the page reads the number from (the first that carries it, as `calc` picks it), else the set's.
fn colour_donor(doc: &Document, base: &Theme, wanted: u32) -> Option<Arc<[u8]>> {
    let set = color_set_by_scheme(wanted)?;
    if number(base.color_scheme_id.as_ref()) == wanted {
        return None;
    }
    let held = doc.themes.iter().find(|t| number(t.color_scheme_id.as_ref()) == wanted);
    Some(held.map_or_else(|| Arc::clone(&set.theme.bytes), |t| Arc::clone(&t.bytes)))
}

/// Makes sure the drawing holds the part [`composite_part`] gives, adding it where it does not. Returns whether a part was added.
pub(super) fn ensure_composite(
    doc: &mut Document,
    now: Selection,
    target: Selection,
    chosen: Option<(ListKind, &OfferedScheme)>,
) -> Result<bool, Problem> {
    match composite_part(doc, now, target, chosen)? {
        (_, true) => Ok(false),
        (bytes, false) => add_theme_part(doc, &bytes),
    }
}

/// The part of the page's theme with the colour set, effect scheme and connector scheme of `target`: the drawing's own where it holds one, else a
/// copy of the page's part with what it lacks. `now` is what the page selects, and `chosen` the scheme whose lists a command gives (a colour set
/// is named by `target`). Returns the part's bytes and whether the drawing holds the part. The drawing is not changed.
pub(super) fn composite_part(
    doc: &Document,
    now: Selection,
    target: Selection,
    chosen: Option<(ListKind, &OfferedScheme)>,
) -> Result<(Arc<[u8]>, bool), Problem> {
    // The page's own part is, of the parts of its theme that carry the lists it selects now, the one with its colours, else the one with the theme's own
    // colours, else the first; and with none, the first part of its theme. A drawing that holds no part of the theme copies the catalogue's.
    let of_theme = || doc.themes.iter().filter(|t| number(t.theme_scheme_id.as_ref()) == now.theme);
    // A custom colour set's part is not the theme's own: it is copied only where the drawing holds no other part of the theme.
    let plain = || of_theme().filter(|t| !is_custom(t));
    let listed = || plain().filter(|t| ListKind::Effects.id_of(t) == now.effects && ListKind::Connectors.id_of(t) == now.connectors);
    let coloured = |wanted: u32| listed().find(|t| number(t.color_scheme_id.as_ref()) == wanted);
    let own =
        coloured(now.colours).or_else(|| coloured(now.theme)).or_else(|| listed().next()).or_else(|| plain().next()).or_else(|| of_theme().next());
    let base: Arc<[u8]> = match own {
        Some(t) => Arc::clone(&t.bytes),
        None => by_scheme(now.theme)
            .map(|t| Arc::clone(&t.bytes))
            .ok_or_else(|| Problem::failed("the drawing holds no part of the page's theme, so there is no part to copy"))?,
    };
    let read = read_theme_part("theme.xml", &base);
    let colours = match color_set_by_scheme(target.colours) {
        Some(_) => target.colours,
        None => number(read.color_scheme_id.as_ref()),
    };
    let wanted = [now.theme, colours, number(read.font_scheme_id.as_ref()), target.effects, target.connectors];
    let held = |carried: [u32; 5]| of_theme().find(|t| numbers(t) == carried).map(|t| (Arc::clone(&t.bytes), true));
    if let Some(found) = held(wanted) {
        return Ok(found);
    }
    let given = |kind: ListKind| chosen.filter(|(of, _)| *of == kind).map(|(_, scheme)| scheme);
    let effects = donor(doc, &read, ListKind::Effects, target.effects, given(ListKind::Effects));
    let connectors = donor(doc, &read, ListKind::Connectors, target.connectors, given(ListKind::Connectors));
    let mut bytes: Vec<u8> = if effects.is_none() && connectors.is_none() {
        base.to_vec()
    } else {
        compose_theme_part(&base, effects.as_deref(), connectors.as_deref()).map_err(|e| Problem::failed(e.to_string()))?
    };
    if let Some(set) = colour_donor(doc, &read, target.colours) {
        bytes = compose_colour_scheme(&bytes, &set).map_err(|e| Problem::failed(e.to_string()))?;
    }
    // A set of lists nothing gives is left as the page's part has it, and then the copy may be a part the drawing holds already.
    let made = numbers(&read_theme_part("theme.xml", &bytes));
    Ok(held(made).unwrap_or_else(|| (Arc::from(bytes), false)))
}
