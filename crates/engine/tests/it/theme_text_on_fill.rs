//! The words on a themed shape are drawn apart from the shape's own fill.
//!
//! The Basic Flowchart's Start/End and Decision hold the Quick Style cells their spec records (M13): 102 in every colour and every matrix. Matrix 102 is the
//! third style of the page's style variant, whose fill is the colour the fill colour cell picks, and the text took the colour the font colour cell picks from a font entry of `phClr`: the same
//! colour as the fill, so the words could not be seen. The theme's own lists (`theme/kit.rs`) are where the text colour comes from, so they are what keeps the words readable.
//!
//! **Readable** is measured as the contrast ratio of WCAG 2 between the text colour and every colour the fill paints with (the fill, and each stop of a gradient): text drawn in its own fill
//! colour has 1:1. The floor [`READABLE`] is ours: the words of Process on its pale fill, which read, stand at about 2.5:1.

use diacraft_engine::Session;
use diacraft_engine::formatting::{Rgb, ShapeLook, look_of};
use serde_json::json;

use crate::edit::id_of;
use crate::run;

/// The lowest contrast ratio at which the words count as readable on their fill.
pub(crate) const READABLE: f64 = 1.5;

/// The relative luminance of WCAG 2 of an sRGB colour.
fn luminance(c: Rgb) -> f64 {
    let linear = |v: u8| {
        let v = f64::from(v) / 255.0;
        if v <= 0.040_45 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * linear(c.0) + 0.7152 * linear(c.1) + 0.0722 * linear(c.2)
}

/// The contrast ratio of WCAG 2 between two colours: 1 for the same colour, 21 for black on white.
pub(crate) fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// The lowest contrast of a shape's text colour with the colours its fill paints with, or `None` where the fill paints nothing.
pub(crate) fn worst_contrast(look: &ShapeLook) -> Option<f64> {
    let stops = look.fx.gradient.iter().flat_map(|g| g.stops.iter().map(|s| s.colour));
    look.fill.into_iter().chain(stops).map(|behind| contrast(look.color, behind)).reduce(f64::min)
}

/// Whether the words are drawn in exactly a colour the fill paints with: the fill, or a stop of its gradient.
pub(crate) fn in_its_own_fill(look: &ShapeLook) -> bool {
    look.fill == Some(look.color) || look.fx.gradient.iter().any(|g| g.stops.iter().any(|s| s.colour == look.color))
}

fn rgb(hex: u32) -> Rgb {
    Rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// A new drawing from the Basic Flowchart in `units`, with a Start/End, a Decision and a Process dropped and a word typed on each. → their looks, in that order.
fn three_flowchart_shapes(units: &str) -> Vec<ShapeLook> {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"template": "basic_flowchart", "units": units}));
    let ids: Vec<u32> = [("terminator", 7.6, "TermWord"), ("decision", 4.6, "DecWord"), ("process", 2.9, "ProcWord")]
        .into_iter()
        .map(|(master, y, word)| {
            let id = id_of(&run(&mut s, "shape.drop", json!({"master": master, "stencil": "flowchart", "page": 1, "x": 3.0, "y": y})));
            run(&mut s, "shape.set_text", json!({"id": id, "text": word}));
            id
        })
        .collect();
    look_of(s.document().expect("a drawing"), 1, &ids).expect("the looks of the three shapes")
}

#[test]
fn the_words_on_start_end_and_decision_of_the_basic_flowchart_are_not_drawn_in_their_fill_colour() {
    for units in ["us", "metric"] {
        let looks = three_flowchart_shapes(units);
        let [terminator, decision, process] = [&looks[0], &looks[1], &looks[2]];
        // The fills are the template's design: the plain colour of variant colour 2 for the two of style 102, and the pale tint of colour 0 for Process.
        assert_eq!(terminator.fill, Some(rgb(0xA7C957)), "{units}: Start/End's fill");
        assert_eq!(decision.fill, Some(rgb(0xA7C957)), "{units}: Decision's fill");
        assert_eq!(process.fill, Some(rgb(0xD0DED0)), "{units}: Process's fill");
        // Process's words, which read, keep their colour; the words on the plain colour are the theme's dark colour, `dk1` (the owner's ruling of 2026-12-08, Q-FLOWTEXT (a)).
        assert_eq!(process.color, rgb(0x4C9A52), "{units}: Process's words");
        assert_eq!(terminator.color, rgb(0x1E2A20), "{units}: Start/End's words");
        assert_eq!(decision.color, rgb(0x1E2A20), "{units}: Decision's words");
        for (name, look) in [("Start/End", terminator), ("Decision", decision), ("Process", process)] {
            let worst = worst_contrast(look).expect("a filled shape");
            assert!(
                look.fill != Some(look.color) && worst >= READABLE,
                "{units}: {name}'s words are drawn in {:?} on {:?}, a contrast of {worst:.2}:1 (at least {READABLE}:1 reads)",
                look.color,
                look.fill
            );
        }
    }
}

/// A scheme that is no theme gives the page its own six font entries, and the page keeps its style variant, which picks the third entry for a plain colour: so a scheme
/// must hold the themes' fonts, or picking one would draw the words in their fill's own colour again.
#[test]
fn an_effects_pick_keeps_the_words_on_start_end_and_decision_apart_from_their_fill() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"template": "basic_flowchart", "units": "us"}));
    let ids: Vec<u32> = [("terminator", 7.6), ("decision", 4.6)]
        .into_iter()
        .map(|(master, y)| {
            let id = id_of(&run(&mut s, "shape.drop", json!({"master": master, "stencil": "flowchart", "page": 1, "x": 3.0, "y": y})));
            run(&mut s, "shape.set_text", json!({"id": id, "text": "Word"}));
            id
        })
        .collect();
    let listed = run(&mut s, "theme.list", json!({}));
    let schemes: Vec<String> = listed["schemes"]
        .as_array()
        .expect("the schemes")
        .iter()
        .filter(|scheme| scheme["kind"] == "scheme")
        .filter_map(|scheme| scheme["id"].as_str().map(str::to_owned))
        .collect();
    assert_eq!(schemes.len(), 12, "the schemes that are no themes: {schemes:?}");
    for scheme in &schemes {
        run(&mut s, "theme.effects", json!({"scheme": scheme}));
        for look in look_of(s.document().expect("a drawing"), 1, &ids).expect("the looks") {
            let worst = worst_contrast(&look).expect("a filled shape");
            assert!(!in_its_own_fill(&look) && worst >= READABLE, "{scheme}: {:?} on {:?}, {worst:.2}:1", look.color, look.fill);
            assert_eq!(look.color, rgb(0x1E2A20), "{scheme}: the words stay the theme's dark colour");
        }
    }
}

/// A master of the Flowchart stencil for each Quick Style number its masters hold in every colour and matrix (M13): 100, 101, 102 and 103.
const ONE_OF_EACH_STYLE: [(&str, u32); 4] = [("process", 100), ("document", 101), ("decision", 102), ("data", 103)];

/// The five themes of the catalogue.
const THEMES: [&str; 5] = ["tidepool", "fernwood", "cinderglow", "inkstone", "plumline"];

/// Theme, colour variant, style variant and master of the shapes whose words stay under [`READABLE`] with the theme's lists as the owner ruled them (Q-FLOWTEXT (a)): the pale
/// tint of style 1 under words of its own colour, on Cinderglow's light yellow (`#efc24f` on `#f9e9d0`, 1.41:1), which only the Opposite colours give a Quick Style 100 shape. It is
/// left as it is in 0.2.6 and listed for 0.2.9 (the owner's ruling Q-FLOWSWEEP1 (a), 2026-12-08); every other shape must read.
const PALE_ON_LIGHT: [(&str, u32, u32, &str); 2] = [("cinderglow", 3, 0, "process"), ("cinderglow", 3, 3, "process")];

#[test]
fn in_every_theme_and_every_pair_of_variants_the_words_of_each_quick_style_read_on_its_fill() {
    let mut unreadable = Vec::new();
    let mut checked = 0;
    for theme in THEMES {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({}));
        run(&mut s, "stencil.open", json!({"id": "flowchart"}));
        let ids: Vec<u32> = ONE_OF_EACH_STYLE
            .iter()
            .enumerate()
            .map(|(k, (master, _))| {
                let x = 1.5 + 2.0 * k as f64;
                let id = id_of(&run(&mut s, "shape.drop", json!({"master": master, "stencil": "flowchart", "page": 1, "x": x, "y": 4.0})));
                run(&mut s, "shape.set_text", json!({"id": id, "text": "Word"}));
                id
            })
            .collect();
        run(&mut s, "theme.apply", json!({"theme": theme}));
        for colours in 0..4 {
            for styles in 0..4 {
                run(&mut s, "theme.variant", json!({"colors": colours, "styles": styles}));
                let looks = look_of(s.document().expect("a drawing"), 1, &ids).expect("the looks");
                for ((master, style), look) in ONE_OF_EACH_STYLE.iter().zip(&looks) {
                    let worst = worst_contrast(look).expect("a filled shape");
                    checked += 1;
                    let known = PALE_ON_LIGHT.contains(&(theme, colours, styles, *master));
                    if in_its_own_fill(look) || (worst < READABLE && !known) {
                        unreadable.push(format!(
                            "{theme}, colours {colours}, styles {styles}: {master} ({style}) has {:?} on {:?} (stops {:?}), {worst:.2}:1",
                            look.color,
                            look.fill,
                            look.fx.gradient.as_ref().map(|g| g.stops.iter().map(|s| s.colour).collect::<Vec<_>>())
                        ));
                    }
                }
            }
        }
    }
    assert_eq!(checked, THEMES.len() * 16 * ONE_OF_EACH_STYLE.len());
    assert!(unreadable.is_empty(), "{} of {checked} shapes draw their words where they cannot be read:\n{}", unreadable.len(), unreadable.join("\n"));
}

/// The stencils whose masters put their words beside or below a dark icon, which the comparison with the first part's fill takes for words on it (the pictures
/// sweep): the floor is not asked of them. Words drawn in exactly their fill's colour are still refused.
const LABEL_OUTSIDE: [&str; 5] = ["cloud-databases", "legend", "uml-class", "uml-component", "uml-deployment"];

/// The stencils whose words stand on a part drawn with the line, not on the fill: Road Shapes draw each road as a thick dark line with white words on it, and the fill under them paints
/// nothing one sees (the pictures of the sweep). The comparison with the fill does not apply to them.
const WORDS_ON_THE_LINE: [&str; 1] = ["road-shapes"];

/// The colour of a page with no background of its own, which words off their shape stand on.
const PAGE: Rgb = Rgb(255, 255, 255);

/// A number a cell of the dropped shape `id` holds, by the cell's name.
fn number(d: &diacraft_doc::Document, id: u32, name: &str) -> Option<f64> {
    let at = d.find_shape(diacraft_doc::Owner::Page(crate::figure_scale::first_page(d)), id)?;
    let res = diacraft_doc::Resolver::new(d);
    let found = res.resolve(&diacraft_doc::SheetRef::Shape(at), &diacraft_doc::CellAddr::direct(name))?;
    let value = found.value.cell?.value.as_ref()?;
    value.number().or_else(|| match value.text().to_ascii_uppercase().as_str() {
        "TRUE" => Some(1.0),
        "FALSE" => Some(0.0),
        _ => None,
    })
}

/// Where the shape's text block lies: `None` where it overlaps the box; off the box, `Some(true)` where the words grow away from the shape whatever lines they take (the block is
/// beside the box, or below it with its words starting at its top, `VerticalAlign` 0, or above it with its words ending at its bottom, 2), and `Some(false)` where they are centred in a
/// block below or above it, which they leave towards the shape when they are taller than it. An edge within a thousandth of an inch of the box is on it: the specs' shares have three
/// figures, which leave a block below a node a few ten-thousandths of an inch over its edge.
fn block_off_the_box(d: &diacraft_doc::Document, id: u32) -> Option<bool> {
    let cell = |name| number(d, id, name).unwrap_or(f64::NAN);
    let (width, height) = (cell("Width"), cell("Height"));
    let left = cell("TxtPinX") - cell("TxtLocPinX");
    let bottom = cell("TxtPinY") - cell("TxtLocPinY");
    let (right, top) = (left + cell("TxtWidth"), bottom + cell("TxtHeight"));
    let align = number(d, id, "VerticalAlign").unwrap_or(1.0);
    let tiny = 1.0e-3;
    if right <= tiny || left >= width - tiny {
        Some(true)
    } else if top <= tiny {
        Some(align < 0.5)
    } else if bottom >= height - tiny {
        Some(align > 1.5)
    } else {
        None
    }
}

/// Whether the words of the shape `id` stay in its text block: as they wrap in its width, they are no taller than it, margins and all (`TEXTHEIGHT`), so that centred words do not
/// reach past its edges.
fn words_in_their_block(s: &mut Session, id: u32) -> bool {
    let answer = run(s, "sheet.evaluate", json!({"id": id, "page": 1, "formula": "IF(TEXTHEIGHT(TheText,TxtWidth)<=TxtHeight+0.001,1,0)"}));
    answer["value"].as_f64().is_some_and(|v| v > 0.5)
}

/// Whether the shape keeps its words hidden (`HideText`), so that none are drawn.
fn words_hidden(d: &diacraft_doc::Document, id: u32) -> bool {
    number(d, id, "HideText").is_some_and(|n| n.abs() > 0.5)
}

/// What the sweep found on one start of one template.
#[derive(Default)]
struct Sweep {
    checked: usize,
    refused: usize,
    unreadable: Vec<String>,
}

/// Drops every master the `stencils` list on a new drawing from `template` in `units`, types a word on each, and checks that the words read on what they stand on: the shape's
/// fill (and every gradient stop), or the page where the words stand off the shape (the text block lies off its box and the words cannot grow back over it). Hidden words are not
/// drawn and are passed over.
fn sweep_start(template: &str, units: &str, label: &str, stencils: &[&'static str], found: &mut Sweep) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"template": template, "units": units}));
    let mut dropped = Vec::new();
    for &stencil in stencils {
        let Some(spec) = diacraft_engine::stencil::builtin_stencil(stencil) else { continue };
        for master in spec.listed().filter(|m| !m.is_hidden()) {
            let k = dropped.len();
            let (x, y) = (1.0 + (k % 12) as f64 * 0.8, 1.0 + (k / 12) as f64 * 0.8);
            let Ok(made) = s.execute("shape.drop", &json!({"master": master.id, "stencil": stencil, "page": 1, "x": x, "y": y})) else {
                found.refused += 1;
                continue;
            };
            let Some(id) = made["id"].as_u64().and_then(|id| u32::try_from(id).ok()) else {
                found.refused += 1;
                continue;
            };
            if s.execute("shape.set_text", &json!({"id": id, "text": "Word"})).is_err() {
                found.refused += 1;
                continue;
            }
            dropped.push((stencil, master.id, id));
        }
    }
    let ids: Vec<u32> = dropped.iter().map(|d| d.2).collect();
    let d = s.document().expect("a drawing");
    let looks = look_of(d, 1, &ids).expect("the looks");
    let placed: Vec<(bool, Option<bool>)> = ids.iter().map(|id| (words_hidden(d, *id), block_off_the_box(d, *id))).collect();
    for (((stencil, master, id), look), (hidden, off)) in dropped.iter().zip(&looks).zip(placed) {
        found.checked += 1;
        if hidden || WORDS_ON_THE_LINE.contains(stencil) {
            continue;
        }
        let off = match off {
            Some(true) => true,
            Some(false) => words_in_their_block(&mut s, *id),
            None => false,
        };
        let (worst, own) = if off { (Some(contrast(look.color, PAGE)), look.color == PAGE) } else { (worst_contrast(look), in_its_own_fill(look)) };
        let Some(worst) = worst else { continue };
        if own || (worst < READABLE && !LABEL_OUTSIDE.contains(stencil)) {
            found.unreadable.push(format!(
                "{template} ({units}){label}: {stencil}/{master} has {:?} on {:?} (stops {:?}), {worst:.2}:1",
                look.color,
                look.fill,
                look.fx.gradient.as_ref().map(|g| g.stops.iter().map(|s| s.colour).collect::<Vec<_>>())
            ));
        }
    }
}

/// The owner's sweep: for every bundled template whose page selects a theme, in each of its unit systems, every master of the stencils it opens is dropped with a word
/// typed on it, and the words must read on what they stand on. A page with no theme takes no colour from the theme's lists, and a stencil seen with the same theme and variants on an
/// earlier template is not dropped again: the colours are the same.
#[test]
fn on_every_themed_template_the_words_of_every_master_it_opens_read_on_the_shapes_fill() {
    let mut seen = std::collections::BTreeSet::new();
    let mut found = Sweep::default();
    for template in diacraft_engine::template::templates() {
        for start in template.variants() {
            let Some(theme) = start.page.theme else { continue };
            let fresh: Vec<&str> = start.stencils.iter().copied().filter(|st| seen.insert((theme, *st))).collect();
            if !fresh.is_empty() {
                sweep_start(template.id, start.units.word(), &format!(", {theme:?}"), &fresh, &mut found);
            }
        }
    }
    let Sweep { checked, refused, unreadable } = found;
    assert!(checked > 300, "the themed templates open hundreds of masters: {checked} checked, {refused} refused");
    assert!(refused * 20 < checked, "most masters drop on a bare page: {refused} refused of {}", checked + refused);
    assert!(unreadable.is_empty(), "{} of {checked} shapes draw their words where they cannot be read:\n{}", unreadable.len(), unreadable.join("\n"));
}

/// The same sweep on the Directional Map, whose page has no theme: its signs keep white words of their own (M13), which must stand on a dark sign.
#[test]
fn on_the_directional_map_the_words_of_every_master_it_opens_read_on_what_they_stand_on() {
    let template = diacraft_engine::template::templates().iter().find(|t| t.id == "directional_map").expect("the Directional Map template");
    let mut found = Sweep::default();
    for start in template.variants() {
        sweep_start(template.id, start.units.word(), "", start.stencils, &mut found);
    }
    let Sweep { checked, refused, unreadable } = found;
    assert!(checked > 100, "the Directional Map opens its map stencils: {checked} checked, {refused} refused");
    assert!(unreadable.is_empty(), "{} of {checked} shapes draw their words where they cannot be read:\n{}", unreadable.len(), unreadable.join("\n"));
}
