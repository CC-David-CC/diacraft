//! Theme commands: the Design tab's Themes and Variants galleries, the theme colour sets of the Colors menu, the Effects and Connectors menus
//! The Embellishment menu and Apply Theme to New Shapes and the custom colour sets of a drawing. The rules are in `theme/apply.rs`,
//! `theme/custom.rs` and `docs/editing-commands.md`, "Themes", "Theme colour sets", "Theme effects and connectors", "Embellishment and Apply Theme to New Shapes" and "Custom theme
//! colours".
//!
//! A page is named by `page`; left out, it is the first page that is not a background. `scope` is `page` (the one
//! page, the default) or `all` (every page of the drawing, backgrounds too: "a theme's menu chooses the current page or all pages, and pages in one
//! file can differ").

use diacraft_color::Rgba;
use serde_json::{Map, Value, json};

use super::effects::target_page;
use super::params::{optional_bool, optional_whole, page_for, required_ids};
use super::{CommandSpec, always, has_document, optional_text, required_text};
use crate::Session;
use crate::error::{Result, bad, failed, shown};
use crate::formatting::{Rgb, look_of};
use crate::theme::{
    self, Applied, CUSTOM_PREFIX, CatalogueTheme, Choice, ColorSet, CustomSet, ListKind, OfferedScheme, PreviewChoice, Selection, SetEdit,
    VARIANT_NAMES,
};
use crate::undo_label;

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            query "theme.list",
            "Themes",
            ["Design", "Themes"],
            None,
            "page: whole number, optional, the id of the page whose theme is told (default: the first page that is not a background)",
            always,
            list
        ),
        cmd!(
            "theme.apply",
            "Apply Theme",
            ["Design", "Themes"],
            None,
            "theme: text, the id of a theme in theme.list (tidepool, fernwood, ...), or none for no theme; \
             variant: whole number, optional, 0 to 3, the variant of the theme's colours and styles (default 0); \
             scope: text, optional, page (the default) or all; \
             page: whole number, optional, the id of the page (default: the first page that is not a background), and not given with scope all. A call that changes nothing at all because a locked layer or a theme lock passed shapes over fails",
            has_document,
            apply
        ),
        cmd!(
            "theme.variant",
            "Theme Variant",
            ["Design", "Variants"],
            None,
            "variant: whole number, optional, 0 to 3, the variant of both the colours and the styles of the theme the page has; \
             colors: whole number, optional, 0 to 3, a variant of the colours alone; \
             styles: whole number, optional, 0 to 3, a variant of the styles alone (give variant, colors or styles, and variant not with the others); \
             scope: text, optional, page (the default) or all; \
             page: whole number, optional, the id of the page (default: the first page that is not a background), and not given with scope all. A call that changes nothing at all because a locked layer or a theme lock passed shapes over fails",
            has_theme,
            variant
        ),
        cmd!(
            "theme.color_set",
            "Theme Color Set",
            ["Design", "Variants"],
            None,
            "set: text, the id of a colour set in theme.list's color_sets (brine_ledger, fennel_bank, ...), or custom:<name> of its custom_sets, which only a page with a theme takes; \
             scope: text, optional, page (the default) or all; \
             page: whole number, optional, the id of the page (default: the first page that is not a background), and not given with scope all. A call that changes nothing at all because a locked layer or a theme lock passed shapes over fails",
            has_document,
            color_set
        ),
        cmd!(
            "theme.effects",
            "Theme Effects",
            ["Design", "Variants"],
            None,
            "scheme: text, the id of a scheme in theme.list's schemes (tidepool, moonhalo, barkprint, ...) whose effects the page takes; \
             scope: text, optional, page (the default) or all; \
             page: whole number, optional, the id of the page (default: the first page that is not a background), and not given with scope all",
            has_theme,
            effects
        ),
        cmd!(
            "theme.connectors",
            "Theme Connectors",
            ["Design", "Variants"],
            None,
            "scheme: text, the id of a scheme in theme.list's schemes (tidepool, moonhalo, switchback, ...) whose connectors the page takes; \
             scope: text, optional, page (the default) or all; \
             page: whole number, optional, the id of the page (default: the first page that is not a background), and not given with scope all",
            has_theme,
            connectors
        ),
        cmd!(
            "theme.embellishment",
            "Embellishment",
            ["Design", "Variants"],
            None,
            "level: text, automatic (the level of the page's style variant), low, medium or high; \
             scope: text, optional, page (the default) or all; \
             page: whole number, optional, the id of the page (default: the first page that is not a background), and not given with scope all",
            has_theme,
            embellishment
        ),
        cmd!(
            "shape.allow_themes",
            "Allow Themes",
            ["Home", "Shape Styles"],
            None,
            "ids: array of whole numbers, the shapes to clear or tick Allow Themes for (a shape with LockFormat is passed over and listed in the answer's locked, with says, the words of why, and a call of only such shapes is refused in words); \
             allow: true or false, false clears Allow Themes and true ticks it again. Clearing writes on each shape, as plain values with no formula, 1 in LockThemeColors, LockThemeEffects, LockThemeConnectors, LockThemeFonts, LockThemeIndex and LockVariation \
             and in ThemeIndex, ColorSchemeIndex, EffectSchemeIndex, ConnectorSchemeIndex, FontSchemeIndex, VariationColorIndex and VariationStyleIndex the numbers the shape shows now (the page's where it reads the page), so that it looks as before and a later theme, variant or colour set leaves it. \
             Ticking takes the six locks and the seven numbers away from a shape that reads as cleared, where they are plain values, so that it follows its page again (a lock its master gives is answered with a 0 of its own). One undo step named Allow Themes, and none when nothing changes. Answers {page, allow, changed, kept?, locked?, says?}, kept the shapes a GUARD formula kept as they were; \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes)",
            has_document,
            allow_themes
        ),
        cmd!(
            "shape.remove_theme",
            "Remove Theme",
            ["Home", "Shape Styles"],
            None,
            "ids: array of whole numbers, the shapes to take the theme off, each with the shapes inside it (a shape with LockFormat is passed over and listed in the answer's locked, with says, the words of why, and a shape whose Allow Themes is cleared is passed over and listed in cleared, and a call of only such shapes is refused in words). \
             Each of them that shows a theme is given, as plain values with no unit and no formula, 0 in ColorSchemeIndex, ConnectorSchemeIndex, EffectSchemeIndex, EmbellishmentIndex, FontSchemeIndex, ThemeIndex, VariationColorIndex and VariationStyleIndex, and its own plain LineWeight is taken away, so that it is drawn with the look of no theme. Nothing else is written. A later theme, variant, colour set, effects or connectors of the page takes the eight cells away again and the shape follows its page. One undo step named Remove Theme, and none when no shape named has a theme to remove. Answers {page, changed, cleared?, kept?, locked?, says?}, kept the shapes a GUARD formula kept a cell of; \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes)",
            has_document,
            remove_theme
        ),
        cmd!(
            query "theme.apply_to_new_shapes",
            "Apply Theme to New Shapes",
            ["Design", "Themes"],
            None,
            "on: true or false, optional, whether a new shape on a page with a theme takes the theme, and left out the setting is told and not changed. \
             It is the person's setting and not the drawing's, with no undo step, and a program that keeps settings keeps it",
            always,
            apply_to_new_shapes
        ),
        cmd!(
            query "theme.colors",
            "Theme Colors",
            ["Home", "Shape Styles"],
            None,
            "page: whole number, optional, the id of the page whose theme's colours are told (default: the first page that is not a background)",
            has_document,
            colors
        ),
        cmd!(
            query "theme.preview",
            "Preview Theme",
            ["Design", "Themes"],
            None,
            "theme: text, optional, the id of a theme in theme.list, or none for no theme, as theme.apply takes it; \
             variant: whole number, optional, 0 to 3, with theme the variant of the theme's colours and styles, and without it a variant of the theme the page has; \
             colors: whole number, optional, 0 to 3, a variant of the colours alone (without theme); \
             styles: whole number, optional, 0 to 3, a variant of the styles alone (without theme); \
             color_set: text, optional, the id of a colour set in theme.list's color_sets or custom_sets, alone (without theme, variant, colors or styles); \
             effects: text, optional, the id of a scheme in theme.list's schemes, as theme.effects takes it, alone; \
             connectors: text, optional, the id of a scheme in theme.list's schemes, as theme.connectors takes it, alone; \
             scope: text, optional, page (the default) or all; \
             page: whole number, optional, the id of the page (default: the first page that is not a background), and not given with scope all; \
             ids: array of whole numbers, optional, shapes of the page whose fill, line and text colour are told as the preview shows them",
            has_document,
            preview
        ),
        cmd!(
            "theme.colors_new",
            "New Theme Colors",
            ["Design", "Variants"],
            None,
            "name: text, 1 to 64 characters, no control characters, the name of the new set, which no master of the drawing has; \
             colors: object, the nine colours as #RRGGBB text: accent1, accent2, accent3, accent4, accent5, accent6, dark, light and background; \
             scope: text, optional, page (the default) or all, which passes over the pages with no theme; \
             page: whole number, optional, the id of the page that takes the set (default: the first page that is not a background), and not given with scope all",
            has_theme,
            colors_new
        ),
        cmd!(
            "theme.colors_edit",
            "Edit Theme Colors",
            ["Design", "Variants"],
            None,
            "name: text, the name of a set in theme.list's custom_sets; \
             colors: object, optional, any of accent1 to accent6, dark, light and background as #RRGGBB text; \
             new_name: text, optional, the name the set takes (give colors, new_name or both)",
            has_custom_colors,
            colors_edit
        ),
        cmd!(
            "theme.colors_duplicate",
            "Duplicate Theme Colors",
            ["Design", "Variants"],
            None,
            "name: text, the name of a set in theme.list's custom_sets, of which the drawing takes a copy under the next free name",
            has_custom_colors,
            colors_duplicate
        ),
        cmd!(
            "theme.colors_delete",
            "Delete Theme Colors",
            ["Design", "Variants"],
            None,
            "name: text, the name of a set in theme.list's custom_sets that no page, shape or style of the drawing uses",
            has_custom_colors,
            colors_delete
        ),
    ]
}

fn hex(c: Rgba) -> String {
    format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b)
}

/// A document is open and a page of it has a theme: a variant is a variant of a theme, so the command waits for one.
/// A drawing of several pages may hold a theme on one page and none on another; the pages that have none are then left out or refused in words.
fn has_theme(s: &Session) -> std::result::Result<(), String> {
    let doc = s.document().ok_or_else(|| "no document open".to_owned())?;
    if doc.pages.iter().any(|page| theme::selection_of(doc, page.id).is_some_and(|sel| sel.is_themed())) {
        Ok(())
    } else {
        Err("the page has no theme: apply one first".to_owned())
    }
}

/// A document is open and it holds a custom set of theme colours.
fn has_custom_colors(s: &Session) -> std::result::Result<(), String> {
    let doc = s.document().ok_or_else(|| "no document open".to_owned())?;
    if theme::has_custom_set(doc) { Ok(()) } else { Err("the drawing has no custom theme colors: make some first".to_owned()) }
}

/// A custom set as the Colors menu shows it: its id, its name and its nine colours.
fn custom_set_json(set: &CustomSet) -> Value {
    let c = set.colours;
    json!({
        "id": set.id(),
        "name": set.name,
        "colours": { "accents": c.accents.map(hex), "dark": hex(c.dark), "light": hex(c.light), "background": hex(c.background) },
    })
}

/// The four colour variants of a part as a list shows them: each with its place, its name, whether it is of one hue, and its seven colours.
fn variants_json(t: &CatalogueTheme) -> Vec<Value> {
    t.def
        .entries
        .colour_variants
        .iter()
        .flatten()
        .enumerate()
        .map(|(i, v)| {
            let colours: Vec<String> = v.colours.iter().flatten().map(|c| hex(*c)).collect();
            json!({ "index": i, "name": VARIANT_NAMES.get(i).copied().unwrap_or(""), "monotone": v.monotone, "colours": colours })
        })
        .collect()
}

/// The theme as a gallery shows it: its palette, its typefaces and its four variants.
fn theme_json(t: &CatalogueTheme, in_drawing: bool) -> Value {
    let c = t.colours();
    let e = &t.def.entries;
    json!({
        "id": t.id,
        "name": t.name,
        "scheme": t.scheme(),
        "in_drawing": in_drawing,
        "colours": {
            "dark1": hex(c[0]), "light1": hex(c[1]), "dark2": hex(c[2]), "light2": hex(c[3]),
            "accents": [hex(c[4]), hex(c[5]), hex(c[6]), hex(c[7]), hex(c[8]), hex(c[9])],
            "hyperlink": hex(c[10]), "followed_hyperlink": hex(c[11]),
            "background": e.background.map(hex),
        },
        "fonts": { "heading": t.def.major_font, "body": t.def.minor_font },
        "variants": variants_json(t),
    })
}

/// A colour set as the Colors menu shows it: its six accents, its two backgrounds with the text of each, what its landscape shows, and its four colour variants.
fn set_json(set: &ColorSet, in_drawing: bool) -> Value {
    let (link, followed) = set.link_colours();
    json!({
        "id": set.id(),
        "name": set.name(),
        "scheme": set.scheme(),
        "in_drawing": in_drawing,
        "motif": set.motif,
        "colours": {
            "accents": set.accents().map(hex_of),
            "light_background": hex_of(set.light_background()), "dark_background": hex_of(set.dark_background()),
            "text_on_light": hex_of(set.text_on_light()), "text_on_dark": hex_of(set.text_on_dark()),
            "hyperlink": hex_of(link), "followed_hyperlink": hex_of(followed),
        },
        "variants": variants_json(&set.theme),
    })
}

/// What a page selects, as a command tells it: the theme by its id (`none`, or `custom` for a number the catalogue does not hold, as a drawing
/// from a file may, or a mix of numbers, as a colour set makes of a theme), the colour set its colour scheme is (`color_set`) and the theme that gives it its formats and fonts
/// (`layout_theme`), both null where there is none, the name of the custom set the page takes (`custom_colors`, else null), the variants, and the seven numbers.
fn selection_json(page: u32, sel: Selection, custom: Option<String>) -> Value {
    let theme = if !sel.is_themed() {
        Value::String("none".to_owned())
    } else {
        match theme::by_scheme(sel.theme) {
            Some(t) if sel.numbers()[..5].iter().all(|n| *n == sel.theme) => Value::String(t.id.to_owned()),
            _ => Value::String("custom".to_owned()),
        }
    };
    let numbers: Vec<Value> = theme::SELECTORS.iter().zip(sel.numbers()).map(|(name, n)| json!({ "cell": name, "value": n })).collect();
    // A page with no theme draws no colours of a set and takes the formats of no theme.
    let set = theme::color_set_by_scheme(sel.colours).filter(|_| sel.is_themed()).map(ColorSet::id);
    let layout = theme::by_scheme(sel.theme).filter(|_| sel.is_themed() && [sel.effects, sel.connectors, sel.fonts] == [sel.theme; 3]).map(|t| t.id);
    json!({
        "page": page,
        "theme": theme,
        "color_set": set,
        "custom_colors": custom,
        "layout_theme": layout,
        "colors": sel.variation_colours,
        "styles": sel.variation_styles,
        "selection": numbers,
    })
}

/// The pages the command works on, from `scope` and `page`.
fn target_pages(s: &Session, p: &Value, cmd: &str) -> Result<(Vec<u32>, &'static str)> {
    let doc = s.document().ok_or_else(|| failed(cmd, "no document open"))?;
    let named = optional_whole(p, "page", cmd)?;
    let scope = optional_text(p, "scope", cmd)?;
    match scope.map(str::to_ascii_lowercase).as_deref() {
        None | Some("page") => {
            let id = match named {
                Some(id) if doc.page(id).is_some() => id,
                Some(id) => return Err(bad(cmd, format!("there is no page {id}"))),
                None => doc.first_foreground_page().map(|page| page.id).ok_or_else(|| bad(cmd, "the document has no pages"))?,
            };
            Ok((vec![id], "page"))
        }
        Some("all") => {
            if named.is_some() {
                return Err(bad(cmd, "give `page`, or scope all, not both"));
            }
            Ok((doc.pages.iter().map(|page| page.id).collect(), "all"))
        }
        Some(other) => Err(bad(cmd, format!("`scope` must be `page` or `all`, not `{}`", shown(other)))),
    }
}

/// The pages a command that changes a theme works on: [`target_pages`], and with scope `all` those of them that have a theme (pages in one file can differ, and one with no theme is
/// left as it is), `none` being the words when no page has one.
fn themed_pages(s: &Session, p: &Value, cmd: &str, none: &str) -> Result<(Vec<u32>, &'static str)> {
    let (mut pages, scope) = target_pages(s, p, cmd)?;
    if scope == "all" {
        let doc = s.document().ok_or_else(|| failed(cmd, "no document open"))?;
        pages.retain(|id| theme::selection_of(doc, *id).is_some_and(|sel| sel.is_themed()));
        if pages.is_empty() {
            return Err(failed(cmd, none));
        }
    }
    Ok((pages, scope))
}

/// The page the answer of a command that works on `pages` speaks of: the first of them that is not a background page, else the first of them (a file lists its background pages first, and a
/// drawing's theme is the theme of the page a person works on).
fn lead_page(doc: &diacraft_doc::Document, pages: &[u32]) -> Option<u32> {
    pages.iter().copied().find(|id| doc.page(*id).is_some_and(|page| !page.background)).or_else(|| pages.first().copied())
}

/// A variant place: 0 to 3.
fn variant_of(p: &Value, key: &str, cmd: &str) -> Result<Option<u8>> {
    match optional_whole(p, key, cmd)? {
        None => Ok(None),
        Some(n) if n <= 3 => Ok(Some(n as u8)),
        Some(_) => Err(bad(cmd, format!("`{key}` must be 0 to 3, the places of the four variants"))),
    }
}

/// → `{themes, color_sets, custom_sets, schemes, variants, page, pages}`: `custom_sets` are the drawing's own sets of theme colours (`id`, `name`, `colours` with six `accents`,
/// `dark`, `light` and `background`), `schemes` are the effect and connector schemes the Variants menu offers (`id`, `name`, `number`, `kind`: `theme` for
/// the lists of a theme, `scheme` for one that is no theme and only `theme.effects` and `theme.connectors` take), and `pages`
/// says for each page of the drawing its effect and connector scheme numbers and its embellishment level (`automatic`, `low`, `medium`, `high`, or `custom` for a number of a file). Besides those: the themes (`id`, `name`, `scheme`, `in_drawing`, `colours`, `fonts`, `variants`), the colour sets (`id`, `name`, `scheme`,
/// `in_drawing`, `motif`, `colours`, `variants`), the four variants' names, and the theme and colour set the page has. `colours` of a theme holds the palette as `#rrggbb`
/// (`dark1`, `light1`, `dark2`, `light2`, six `accents`, `hyperlink`, `followed_hyperlink`, `background`), of a set its six `accents`, `light_background`, `dark_background`,
/// `text_on_light`, `text_on_dark`, `hyperlink` and `followed_hyperlink`, and each variant its seven `colours` and whether it is `monotone`. With no document open `page` is null.
fn list(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "theme.list";
    let doc = s.document();
    let themes: Vec<Value> = theme::catalogue().iter().map(|t| theme_json(t, doc.is_some_and(|d| d.theme_by_index(t.scheme()).is_some()))).collect();
    let sets: Vec<Value> = theme::color_sets()
        .iter()
        .map(|set| {
            let held = doc.is_some_and(|d| d.themes.iter().any(|t| t.color_scheme_id.as_ref().is_some_and(|id| id.scheme_enum == set.scheme())));
            set_json(set, held)
        })
        .collect();
    let page = match doc {
        None => Value::Null,
        Some(_) => {
            let (pages, _) = target_pages(s, p, ID)?;
            let id = pages.first().copied().ok_or_else(|| bad(ID, "the document has no pages"))?;
            let sel = s.document().and_then(|d| theme::selection_of(d, id)).ok_or_else(|| bad(ID, format!("there is no page {id}")))?;
            selection_json(id, sel, s.document().and_then(|d| theme::set_of_page(d, id)).map(|set| set.name))
        }
    };
    let schemes: Vec<Value> =
        theme::offered_schemes().iter().map(|e| json!({ "id": e.id, "name": e.name, "number": e.number, "kind": e.kind })).collect();
    let pages: Vec<Value> = s.document().map_or_else(Vec::new, |d| {
        d.pages
            .iter()
            .map(|page| {
                let sel = theme::selection_of(d, page.id).unwrap_or_default();
                json!({ "page": page.id, "effects": sel.effects, "connectors": sel.connectors, "embellishment": theme::embellishment_of(d, page.id) })
            })
            .collect()
    });
    let custom: Vec<Value> = s.document().map_or_else(Vec::new, |d| theme::custom_sets(d).iter().map(custom_set_json).collect());
    Ok(
        json!({ "themes": themes, "color_sets": sets, "custom_sets": custom, "schemes": schemes, "variants": VARIANT_NAMES, "page": page, "pages": pages }),
    )
}

/// What an application did: the pages and what was written in them.
fn outcome_json(scope: &str, applied: &Applied) -> Map<String, Value> {
    let mut out = Map::new();
    for (key, value) in [
        ("scope", json!(scope)),
        ("pages", json!(applied.pages)),
        ("changed_pages", json!(applied.changed_pages)),
        ("shapes_linked", json!(applied.links_made)),
        ("cells_rewritten", json!(applied.cells_rewritten)),
        ("theme_added", json!(applied.part_added)),
        ("style_added", json!(applied.style_added)),
        // The shapes passed over for a lock: a locked layer's and a theme lock's (the one place of the list part of the answer).
        ("locked", json!(applied.locked.saturating_add(applied.theme_locked))),
    ] {
        out.insert(key.to_owned(), value);
    }
    out
}

/// A theme command that a lock refused whole, so that nothing at all changed, fails: the locked layer's words and the theme locks'.
fn refuse_if_all_locked(cmd: &str, applied: &Applied) -> Result<()> {
    let (layer, theme) = (applied.locked, applied.theme_locked);
    if applied.changed() || (layer == 0 && theme == 0) {
        return Ok(());
    }
    let shapes = |n: usize| if n == 1 { "1 shape".to_owned() } else { format!("{n} shapes") };
    let verb = |n: usize, one: &'static str, many: &'static str| if n == 1 { one } else { many };
    let kept = |n: usize| format!("{} {} own look, as {} theme locks say", shapes(n), verb(n, "keeps its", "keep their"), verb(n, "its", "their"));
    let words = match (layer, theme) {
        (_, 0) => super::protect::on_locked_layer(&format!("{} {}", shapes(layer), verb(layer, "is", "are")), "changed"),
        (0, _) => format!("{}, so nothing was changed{}", kept(theme), crate::draw::protect::CLEAR_LOCK),
        _ => format!(
            "{} {} on a locked layer and {}, so nothing was changed: unlock the layer first{}",
            shapes(layer),
            verb(layer, "is", "are"),
            kept(theme),
            crate::draw::protect::CLEAR_LOCK
        ),
    };
    Err(failed(cmd, words))
}

fn applied_json(theme: &str, variant: u8, scope: &str, applied: &Applied) -> Value {
    let mut out = outcome_json(scope, applied);
    out.insert("theme".to_owned(), json!(theme));
    out.insert("variant".to_owned(), json!(variant));
    Value::Object(out)
}

fn color_set_json(set: &str, scope: &str, applied: &Applied) -> Value {
    let mut out = outcome_json(scope, applied);
    out.insert("color_set".to_owned(), json!(set));
    Value::Object(out)
}

/// The set a parameter names, one of ours or a custom set of the drawing by `custom:<name>`: its id and what applying it chooses.
fn set_named(s: &Session, word: &str, cmd: &str) -> Result<(String, Choice)> {
    let unknown = || bad(cmd, format!("no colour set `{}` (see theme.list)", shown(word)));
    match word.strip_prefix(CUSTOM_PREFIX) {
        Some(name) => {
            let set = s.document().and_then(|d| theme::find_custom_set(d, name)).ok_or_else(unknown)?;
            Ok((set.id(), Choice::Custom(set.master)))
        }
        None => theme::find_color_set(word).map(|set| (set.id().to_owned(), Choice::Colors(set))).ok_or_else(unknown),
    }
}

/// The pages a colour set goes on: [`target_pages`]. A custom set is taken by pages with a theme, so with scope `all` the others are left out.
fn set_pages(s: &Session, p: &Value, cmd: &str, choice: Choice) -> Result<(Vec<u32>, &'static str)> {
    match choice {
        Choice::Custom(_) => themed_pages(s, p, cmd, "no page has a theme: apply one first"),
        _ => target_pages(s, p, cmd),
    }
}

/// Gives pages a theme, or none → `{theme, variant, scope, pages, changed_pages, shapes_linked, cells_rewritten, theme_added, style_added, locked}`:
/// the pages worked on and those that changed, how many times a shape began to follow the `Theme` style, how many scheme cells of shapes were
/// given the page's numbers, whether the theme's part and the style were added to the drawing, and how many shapes on a locked layer were passed over
/// (no link and no cell is written into them). A page that has the theme and variant, with every shape following it, is no undo step.
fn apply(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "theme.apply";
    let word = required_text(p, "theme", ID)?;
    let variant = variant_of(p, "variant", ID)?;
    let (pages, scope) = target_pages(s, p, ID)?;
    let (choice, name) = if word.eq_ignore_ascii_case("none") {
        if variant.is_some() {
            return Err(bad(ID, "`none` takes no variant"));
        }
        (Choice::None, "none".to_owned())
    } else {
        let found = theme::find(word).ok_or_else(|| bad(ID, theme::theme_refusal(word)))?;
        (Choice::Theme(found, variant.unwrap_or(0)), found.id.to_owned())
    };
    // A drawing from an `.odg` bases the `Theme` style it makes on the file's default graphic style (`theme::Base`); any other drawing on the root.
    let base = if crate::odgfile::is_odg(s.source()) { theme::Base::FilesDefault } else { theme::Base::Root };
    s.edit_if(if matches!(choice, Choice::None) { "No theme" } else { "Apply theme" }, |doc| {
        let applied = theme::apply(doc, &pages, choice, base).map_err(|e| e.into_engine(ID))?;
        refuse_if_all_locked(ID, &applied)?;
        Ok((applied_json(&name, variant.unwrap_or(0), scope, &applied), applied.changed()))
    })
}

/// Gives pages a colour set → `{color_set, scope, pages, changed_pages, shapes_linked, cells_rewritten, theme_added, style_added, locked}`, as `theme.apply` answers. A themed
/// page keeps its theme's formats, fonts and style variant and takes the set's colours, which a copy of its theme part holds; a page with no theme takes a set of ours whole and refuses a custom
/// set of the drawing. A set the pages have, with every shape following it, is no undo step.
fn color_set(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "theme.color_set";
    let (id, choice) = set_named(s, required_text(p, "set", ID)?, ID)?;
    let (pages, scope) = set_pages(s, p, ID, choice)?;
    let base = if crate::odgfile::is_odg(s.source()) { theme::Base::FilesDefault } else { theme::Base::Root };
    s.edit_if("Theme color set", |doc| {
        let applied = theme::apply(doc, &pages, choice, base).map_err(|e| e.into_engine(ID))?;
        refuse_if_all_locked(ID, &applied)?;
        Ok((color_set_json(&id, scope, &applied), applied.changed()))
    })
}

/// The nine colours a set holds, in the order `SetEdit` gives them.
const COLOUR_KEYS: [&str; 9] = ["dark", "light", "accent1", "accent2", "accent3", "accent4", "accent5", "accent6", "background"];

/// `#RRGGBB`, in either case.
fn colour_text(text: &str) -> Option<Rgba> {
    let digits = text.strip_prefix('#')?;
    if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    Rgba::from_hex(digits)
}

/// The `colors` object of a command: each key one of [`COLOUR_KEYS`] and each value `#RRGGBB`. `None` where it is left out.
fn colours_given(p: &Value, cmd: &str) -> Result<Option<[Option<Rgba>; 9]>> {
    let object = match p.get("colors") {
        None | Some(Value::Null) => return Ok(None),
        Some(Value::Object(object)) => object,
        Some(_) => return Err(bad(cmd, "`colors` must be an object of colours")),
    };
    let mut out = [None; 9];
    for (key, value) in object {
        let slot = COLOUR_KEYS.iter().position(|k| k == key).and_then(|at| out.get_mut(at));
        let Some(slot) = slot else {
            return Err(bad(cmd, format!("`colors` has no colour `{}`: it has accent1 to accent6, dark, light and background", shown(key))));
        };
        *slot = Some(value.as_str().and_then(colour_text).ok_or_else(|| bad(cmd, format!("the colour `{}` must be text as #RRGGBB", shown(key))))?);
    }
    Ok(Some(out))
}

/// The custom set a command's `name` names.
fn custom_named(s: &Session, p: &Value, cmd: &str) -> Result<CustomSet> {
    let name = required_text(p, "name", cmd)?;
    s.document()
        .and_then(|d| theme::find_custom_set(d, name))
        .ok_or_else(|| bad(cmd, format!("the drawing has no theme colors called `{}` (see theme.list)", shown(name))))
}

/// Makes a set of theme colours of the drawing's own and gives it to pages → `{name, id, scope, pages, changed_pages, shapes_linked, cells_rewritten, theme_added, style_added,
/// locked}`, as `theme.color_set` answers. A page with no theme is refused, and with scope `all` the pages that have none are left out.
fn colors_new(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "theme.colors_new";
    let name = required_text(p, "name", ID)?.to_owned();
    theme::check_set_name(&name).map_err(|why| bad(ID, why))?;
    let given = colours_given(p, ID)?.ok_or_else(|| bad(ID, "give `colors`"))?;
    let missing = || bad(ID, "`colors` takes all nine: accent1 to accent6, dark, light and background");
    let [dark, light, a1, a2, a3, a4, a5, a6, background] = given;
    let colours = diacraft_vsdx::CustomColours {
        dark: dark.ok_or_else(missing)?,
        light: light.ok_or_else(missing)?,
        accents: [
            a1.ok_or_else(missing)?,
            a2.ok_or_else(missing)?,
            a3.ok_or_else(missing)?,
            a4.ok_or_else(missing)?,
            a5.ok_or_else(missing)?,
            a6.ok_or_else(missing)?,
        ],
        background: background.ok_or_else(missing)?,
    };
    let (pages, scope) = themed_pages(s, p, ID, "no page has a theme: apply one first")?;
    let base = if crate::odgfile::is_odg(s.source()) { theme::Base::FilesDefault } else { theme::Base::Root };
    s.edit_if("New Theme Colors", |doc| {
        let master = theme::add_set(doc, &name, &colours).map_err(|e| e.into_engine(ID))?;
        let applied = theme::apply(doc, &pages, Choice::Custom(master), base).map_err(|e| e.into_engine(ID))?;
        let mut out = outcome_json(scope, &applied);
        out.insert("name".to_owned(), json!(name));
        out.insert("id".to_owned(), json!(format!("{CUSTOM_PREFIX}{name}")));
        Ok((Value::Object(out), true))
    })
}

/// Changes a custom set's colours or name, and the pages that use it follow → `{name, id, changed_pages}`. An edit that says what the set holds is no undo step.
fn colors_edit(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "theme.colors_edit";
    let set = custom_named(s, p, ID)?;
    let colours = colours_given(p, ID)?;
    let name = optional_text(p, "new_name", ID)?.map(str::to_owned);
    if let Some(name) = &name {
        theme::check_set_name(name).map_err(|why| bad(ID, why))?;
    }
    if colours.is_none() && name.is_none() {
        return Err(bad(ID, "give `colors`, `new_name` or both"));
    }
    let edit = SetEdit { colours: colours.unwrap_or_default(), name };
    s.edit_if("Edit Theme Colors", |doc| {
        let done = theme::edit_set(doc, &set, &edit).map_err(|e| e.into_engine(ID))?;
        let out = json!({ "name": done.name, "id": format!("{CUSTOM_PREFIX}{}", done.name), "changed_pages": done.pages });
        Ok((out, done.changed))
    })
}

/// Copies a custom set → `{name, id}` of the copy. No page changes.
fn colors_duplicate(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "theme.colors_duplicate";
    let set = custom_named(s, p, ID)?;
    s.edit_if("Duplicate Theme Colors", |doc| {
        let name = theme::duplicate_set(doc, &set).map_err(|e| e.into_engine(ID))?;
        Ok((json!({ "name": name, "id": format!("{CUSTOM_PREFIX}{name}") }), true))
    })
}

/// Takes a custom set out of the drawing → `{name}`. Refused while anything uses it.
fn colors_delete(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "theme.colors_delete";
    let set = custom_named(s, p, ID)?;
    s.edit_if("Delete Theme Colors", |doc| {
        theme::delete_set(doc, &set).map_err(|e| e.into_engine(ID))?;
        Ok((json!({ "name": set.name }), true))
    })
}

/// Picks a variant of the theme the pages have → as `theme.apply` answers, with the theme `custom` or its id as the pages hold it. A page with no
/// theme is an error, and with scope `all` the pages that have none are left out (and it is an error when no page has one).
fn variant(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "theme.variant";
    let (both, colours, styles) = (variant_of(p, "variant", ID)?, variant_of(p, "colors", ID)?, variant_of(p, "styles", ID)?);
    let (colours, styles) = match (both, colours, styles) {
        (Some(v), None, None) => (Some(v), Some(v)),
        (None, None, None) => return Err(bad(ID, "give `variant`, `colors` or `styles`")),
        (Some(_), _, _) => return Err(bad(ID, "`variant` goes alone: give it, or `colors` and `styles`")),
        (None, c, st) => (c, st),
    };
    let (pages, scope) = themed_pages(s, p, ID, "no page has a theme to give a variant")?;
    s.edit_if("Theme variant", |doc| {
        let applied = theme::set_variants(doc, &pages, colours, styles).map_err(|e| e.into_engine(ID))?;
        refuse_if_all_locked(ID, &applied)?;
        let first = lead_page(doc, &pages).unwrap_or(0);
        let sel = theme::selection_of(doc, first).unwrap_or_default();
        let theme = selection_json(first, sel, None)["theme"].as_str().unwrap_or("custom").to_owned();
        let shown_variant = u8::try_from(sel.variation_colours).unwrap_or(0);
        Ok((applied_json(&theme, shown_variant, scope, &applied), applied.changed()))
    })
}

/// The scheme a parameter names, or the refusal in words.
fn scheme_named(word: &str, cmd: &str) -> Result<&'static OfferedScheme> {
    theme::find_scheme(word).ok_or_else(|| bad(cmd, format!("no scheme `{}` (see theme.list)", shown(word))))
}

fn scheme_json(scheme: &OfferedScheme, scope: &str, applied: &Applied) -> Value {
    let mut out = outcome_json(scope, applied);
    out.insert("scheme".to_owned(), json!(scheme.id));
    Value::Object(out)
}

/// `theme.effects` and `theme.connectors` → `{scheme, scope, pages, changed_pages, shapes_linked, cells_rewritten, theme_added, style_added, locked}`, as `theme.apply` answers
/// (`shapes_linked` is 0 and `style_added` false: no shape begins to follow a style). Pages that select the scheme already are not changed, and a call that changes none is no
/// undo step. A page with no theme is refused, and with scope `all` the pages that have none are left out.
fn take_scheme(s: &mut Session, p: &Value, kind: ListKind, id: &str, label: &str) -> Result<Value> {
    let scheme = scheme_named(required_text(p, "scheme", id)?, id)?;
    let (pages, scope) = themed_pages(s, p, id, "no page has a theme")?;
    s.edit_if(label, |doc| {
        let applied = theme::set_scheme(doc, &pages, kind, scheme).map_err(|e| e.into_engine(id))?;
        Ok((scheme_json(scheme, scope, &applied), applied.changed()))
    })
}

fn effects(s: &mut Session, p: &Value) -> Result<Value> {
    take_scheme(s, p, ListKind::Effects, "theme.effects", "Theme Effects")
}

fn connectors(s: &mut Session, p: &Value) -> Result<Value> {
    take_scheme(s, p, ListKind::Connectors, "theme.connectors", "Theme Connectors")
}

/// Gives pages an embellishment level → `{level, scope, pages, changed_pages, shapes_linked, cells_rewritten, theme_added, style_added, locked}`, as `theme.apply` answers (no
/// shape is written into, so the counts of shapes are 0). Pages that have the level are not changed, and a call that changes none is no undo step. A page with no theme is refused, and
/// with scope `all` the pages that have none are left out.
fn embellishment(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "theme.embellishment";
    let word = required_text(p, "level", ID)?;
    let (level, name) = (0_u8..)
        .zip(theme::EMBELLISHMENT_LEVELS)
        .find(|(_, name)| name.eq_ignore_ascii_case(word))
        .ok_or_else(|| bad(ID, format!("`level` must be automatic, low, medium or high, not `{}`", shown(word))))?;
    let (pages, scope) = themed_pages(s, p, ID, "no page has a theme")?;
    s.edit_if("Embellishment", |doc| {
        let applied = theme::set_embellishment(doc, &pages, level).map_err(|e| e.into_engine(ID))?;
        let mut out = outcome_json(scope, &applied);
        out.insert("level".to_owned(), json!(name));
        Ok((Value::Object(out), applied.changed()))
    })
}

/// Tells, and with `on` sets, Apply Theme to New Shapes → `{on}`. The person's setting: the drawing is not changed and nothing is recorded.
/// Clears or ticks Allow Themes for shapes: one undo step, "Allow Themes" → `{page, allow, changed, kept?, locked?, says?}`.
fn allow_themes(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.allow_themes";
    let ids = required_ids(p, "ids", ID)?;
    let Some(Value::Bool(allow)) = p.get("allow") else {
        return Err(bad(ID, "`allow` must be true or false"));
    };
    let allow = *allow;
    let page = target_page(s, p, &ids, ID)?;
    // A shape with LockFormat is passed over and listed, and a call every shape of which has it is refused.
    let (ids, passed) = super::protect::formattable(s, page, &ids, ID)?;
    let mut out = s.edit_if(undo_label::ALLOW_THEMES, |doc| {
        let done = theme::set_allowed(doc, page, &ids, allow).map_err(|problem| problem.into_engine(ID))?;
        let mut out = json!({"page": page, "allow": allow, "changed": done.changed});
        if !done.kept.is_empty()
            && let Some(map) = out.as_object_mut()
        {
            map.insert("kept".to_owned(), json!(done.kept));
        }
        Ok((out, done.changed > 0))
    })?;
    super::protect::note(&passed, "formatted", &mut out);
    Ok(out)
}

/// Takes the theme off shapes: one undo step, "Remove Theme" → `{page, changed, cleared?, kept?, locked?, says?}`.
fn remove_theme(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.remove_theme";
    let ids = required_ids(p, "ids", ID)?;
    let page = target_page(s, p, &ids, ID)?;
    // A shape with LockFormat is passed over and listed, and a call every shape of which has it is refused.
    let (ids, passed) = super::protect::formattable(s, page, &ids, ID)?;
    let mut out = s.edit_if(undo_label::REMOVE_THEME, |doc| {
        let done = theme::remove_theme(doc, page, &ids).map_err(|problem| problem.into_engine(ID))?;
        if ids.iter().all(|id| done.cleared.contains(id)) {
            return Err(failed(
                ID,
                "Allow Themes is cleared for every shape named, so they keep their theme: tick it first (shape.allow_themes with allow true)",
            ));
        }
        let mut out = json!({"page": page, "changed": done.changed});
        if let Some(map) = out.as_object_mut() {
            if !done.cleared.is_empty() {
                map.insert("cleared".to_owned(), json!(done.cleared));
            }
            if !done.kept.is_empty() {
                map.insert("kept".to_owned(), json!(done.kept));
            }
        }
        Ok((out, done.changed > 0))
    })?;
    super::protect::note(&passed, "formatted", &mut out);
    Ok(out)
}

fn apply_to_new_shapes(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "theme.apply_to_new_shapes";
    if let Some(on) = optional_bool(p, "on", ID)? {
        s.set_apply_theme_to_new_shapes(on);
    }
    Ok(json!({ "on": s.apply_theme_to_new_shapes() }))
}

impl Session {
    /// A copy of the drawing with `request` applied to `page`, as `theme.apply` or `theme.variant` would apply it, and **nothing changed**: no command is run, so there is no undo step, no
    /// revision and no unsaved mark, and the redo stack stays. The window draws the copy while a tile is under the pointer (`theme/preview.rs`). A page past the preview's budget is
    /// refused in words.
    pub fn preview_theme(&self, page: u32, request: &theme::PreviewRequest) -> Result<theme::Preview> {
        const ID: &str = "theme.preview";
        let doc = self.document().ok_or_else(|| failed(ID, "no document open"))?;
        let choice = request.choice(doc).map_err(|e| e.into_engine(ID))?;
        let base = if crate::odgfile::is_odg(self.source()) { theme::Base::FilesDefault } else { theme::Base::Root };
        theme::preview(doc, &[page], choice, base).map_err(|e| e.into_engine(ID))
    }
}

/// A colour as `#rrggbb` text.
fn hex_of(c: Rgb) -> String {
    c.hex()
}

/// One swatch of the palette as the answer tells it: the colour it works out to (`null` where the theme cannot answer), the words that name it, and what a command takes to pick it.
fn swatch_json(swatch: &theme::Swatch) -> Value {
    json!({
        "label": swatch.pick.label(),
        "tooltip": swatch.tooltip(),
        "hex": swatch.colour.map(hex_of),
        "pick": swatch.pick.word(),
        "tint": swatch.pick.tint,
        "formula": swatch.pick.formula(),
    })
}

/// The colours of a page's theme as a palette offers them → `{page, themed, theme_colors, variant_colors, standard_colors}`. `theme_colors` is the columns left to right
/// (`column`, 1 to 10, `slot`, `label`, and its six swatches: the colour, then its shades: ten columns, the third and fourth repeating the first two), `variant_colors` the seven
/// colours of the page's colour variant, and `standard_colors` the ten fixed
/// colours. A swatch holds `label`, `tooltip` (colour name, theme colour, shade), `hex` (what the formula works out to on this page), `pick` (what `shape.format` and
/// `text.format` take to put it on: `theme:accent2:40`), `tint` and `formula` (what the cell then holds). With no theme on the page `themed` is false and the
/// colours are the table `THEMEVAL` gives with no theme. Nothing is changed.
fn colors(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "theme.colors";
    let (pages, _) = target_pages(s, p, ID)?;
    let page = pages.first().copied().ok_or_else(|| bad(ID, "the document has no pages"))?;
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    let palette = theme::colours(doc, page).map_err(|e| e.into_engine(ID))?;
    let columns: Vec<Value> = palette
        .columns
        .iter()
        .map(|c| {
            json!({ "column": c.column, "slot": c.slot.id(), "label": c.slot.label(), "swatches": c.swatches.iter().map(swatch_json).collect::<Vec<_>>() })
        })
        .collect();
    let standard: Vec<Value> = theme::STANDARD_COLOURS.iter().map(|(name, c)| json!({ "label": name, "hex": hex_of(*c) })).collect();
    Ok(json!({
        "page": palette.page,
        "themed": palette.themed,
        "theme_colors": columns,
        "variant_colors": palette.variants.iter().map(swatch_json).collect::<Vec<_>>(),
        "standard_colors": standard,
    }))
}

/// What a preview shows of the shapes `ids` of a page: their fill, line and text colour as `#rrggbb`, or `none`.
fn looks_json(doc: &diacraft_doc::Document, page: u32, ids: &[u32]) -> Result<Value> {
    const ID: &str = "theme.preview";
    let looks = look_of(doc, page, ids).map_err(|e| e.into_engine(ID))?;
    let paint = |c: Option<Rgb>| c.map_or_else(|| "none".to_owned(), hex_of);
    Ok(Value::Array(looks.iter().map(|l| json!({ "id": l.id, "fill": paint(l.fill), "line": paint(l.line), "color": hex_of(l.color) })).collect()))
}

/// Works out what a theme, a variant or a colour set would make of the page, **on a copy, and changes nothing** → as `theme.apply` (for a set `theme.color_set`) answers, with `preview` true and, for `ids`, `shapes`: their
/// colours in the copy. No undo step, no new revision, no unsaved mark: the window draws the copy while a tile is under the pointer (`theme/preview.rs`). A page
/// of more than `MAX_PREVIEW_SHAPES` shapes is refused in words.
fn preview(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "theme.preview";
    let (both, colours, styles) = (variant_of(p, "variant", ID)?, variant_of(p, "colors", ID)?, variant_of(p, "styles", ID)?);
    let theme_word = optional_text(p, "theme", ID)?;
    let set_word = optional_text(p, "color_set", ID)?;
    let (effects_word, connectors_word) = (optional_text(p, "effects", ID)?, optional_text(p, "connectors", ID)?);
    let scheme = match (effects_word, connectors_word) {
        (None, None) => None,
        (Some(_), Some(_)) => return Err(bad(ID, "give `effects` or `connectors`, not both")),
        (Some(word), None) => Some((ListKind::Effects, scheme_named(word, ID)?)),
        (None, Some(word)) => Some((ListKind::Connectors, scheme_named(word, ID)?)),
    };
    if scheme.is_some() && (theme_word.is_some() || set_word.is_some() || both.is_some() || colours.is_some() || styles.is_some()) {
        return Err(bad(ID, "`effects` and `connectors` go alone: give one without `theme`, `variant`, `colors`, `styles` and `color_set`"));
    }
    let set = match set_word {
        Some(word) => {
            if theme_word.is_some() || both.is_some() || colours.is_some() || styles.is_some() {
                return Err(bad(ID, "`color_set` goes alone: give it without `theme`, `variant`, `colors` and `styles`"));
            }
            Some(set_named(s, word, ID)?)
        }
        None => None,
    };
    let (pages, scope) = match (scheme, &set) {
        (Some(_), _) => themed_pages(s, p, ID, "no page has a theme")?,
        (None, Some((_, choice))) => set_pages(s, p, ID, *choice)?,
        (None, None) => target_pages(s, p, ID)?,
    };
    // `name` and `shown_variant` are what the answer of a theme or a variant says; a colour set answers as `theme.color_set` does, and a scheme as `theme.effects` does.
    let (choice, name, shown_variant) = match (&set, theme_word) {
        _ if scheme.is_some() => {
            let (kind, found) = scheme.ok_or_else(|| bad(ID, "give a scheme"))?;
            (PreviewChoice::Scheme { kind, scheme: found }, String::new(), 0)
        }
        (Some((_, choice)), _) => (PreviewChoice::Apply(*choice), String::new(), 0),
        (None, Some(word)) if word.eq_ignore_ascii_case("none") => {
            if both.is_some() || colours.is_some() || styles.is_some() {
                return Err(bad(ID, "`none` takes no variant"));
            }
            (PreviewChoice::Apply(Choice::None), "none".to_owned(), 0)
        }
        (None, Some(word)) => {
            if colours.is_some() || styles.is_some() {
                return Err(bad(ID, "with `theme`, give the variant as `variant`"));
            }
            let found = theme::find(word).ok_or_else(|| bad(ID, theme::theme_refusal(word)))?;
            (PreviewChoice::Apply(Choice::Theme(found, both.unwrap_or(0))), found.id.to_owned(), both.unwrap_or(0))
        }
        (None, None) => {
            let (c, st) = match (both, colours, styles) {
                (Some(v), None, None) => (Some(v), Some(v)),
                (None, None, None) => return Err(bad(ID, "give `theme`, `variant`, `colors` or `styles`")),
                (Some(_), _, _) => return Err(bad(ID, "`variant` goes alone: give it, or `colors` and `styles`")),
                (None, c, st) => (c, st),
            };
            (PreviewChoice::Variants { colours: c, styles: st }, "variants".to_owned(), c.or(st).unwrap_or(0))
        }
    };
    let ids: Vec<u32> = match p.get("ids") {
        None | Some(Value::Null) => Vec::new(),
        Some(_) => super::params::required_ids(p, "ids", ID)?,
    };
    let base = if crate::odgfile::is_odg(s.source()) { theme::Base::FilesDefault } else { theme::Base::Root };
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    let made = theme::preview(doc, &pages, choice, base).map_err(|e| e.into_engine(ID))?;
    let mut out = match (&set, scheme) {
        (Some((id, _)), _) => color_set_json(id, scope, &made.applied),
        (None, Some((_, found))) => scheme_json(found, scope, &made.applied),
        (None, None) => applied_json(&name, shown_variant, scope, &made.applied),
    };
    if let Some(map) = out.as_object_mut() {
        map.insert("preview".to_owned(), Value::Bool(true));
        if !ids.is_empty() {
            let page = page_for(&made.document, lead_page(&made.document, &pages), &ids, ID)?;
            map.insert("shapes".to_owned(), looks_json(&made.document, page, &ids)?);
        }
    }
    Ok(out)
}
