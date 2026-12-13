//! Home > Clipboard > Format Painter: copies the look of the shape selected and puts it on the next shape the
//! pointer presses.
//!
//! **The painter is a mode of the drawing area, as a tool is**: a press on the button picks the formatting up, with the pointer a paint cursor over the page,
//! and the next press on a shape paints it; the painter then turns itself off. A double click on the button keeps it on, so that several shapes can be painted in
//! turn (the one source for it is a tutorial, `community-report`), until Escape, the Pointer Tool or any other tool puts it down.
//!
//! **What is copied** is what `shape.formatting` says the first shape selected is: the fill, the line (its colour, weight, dash pattern, cap, compound type and two ends), the
//! transparency of both, a pattern fill and the rounding of its corners, which `shape.format` sets, the gradients of the fill and the line, which `shape.gradient` sets, and the
//! shadow, which `shape.shadow` sets (a source with no shadow takes the shadow away), the reflection, glow, soft edges, bevel and 3-D rotation, which
//! `shape.reflection`, `shape.glow`, `shape.soft_edges`, `shape.bevel` and `shape.rotation_3d` set (a source with no effect of one of the five takes that effect away too), and
//! the face, size, styles, colour and alignment of its text and where the text sits in its block, which `text.format` sets. Nothing of the shape's data or its place is copied.
//! **An effect the source takes from the theme is a link, not constants**: the cells of the shadow, the glow, the reflection,
//! the soft edges, the top bevel and the sketch's four amounts that call `THEMEVAL()` are written so on the shape painted, with the Quick Style numbers the call reads
//! (`shadow_theme` and `effects_theme` of `shape.formatting`, `theme` of each effect's command), so it draws the source's effect and follows a later theme change. A cell the
//! source holds as a constant is painted as a constant, and so are the bottom bevel, the depth and the 3-D rotation, which no theme answers.
//! **The hand-drawn sketch's switch is a constant**, wherever the source takes it from, so the shape painted stays sketched when the
//! drawing's switch or the theme gives no sketch. **The seed is not the source's**: the shape painted keeps the seed it draws with, its own `SketchSeed`, or is given the one
//! made for it where it holds none (`shape.sketch` with `only` and `on` does that for each shape painted). Its four amounts go as the source takes them, and one that comes from
//! a style is not written where the shape painted reads the same from its own styles. A source that draws no sketch sends only the sketch cells it holds, its switch and its
//! amounts (a switch held as off), and one that holds none sends nothing.
//! **A paint is one undo step**: the commands run together as one `command.batch`.
//!
//! **With two shapes or more selected** the first is the source and the others are painted at once, as the page says ("select the source shape, hold Ctrl and click
//! the shapes to change, then choose Format Painter"): no mode is turned on, unless the button was double-clicked.
//!
//! **A shape that is a member of a group cannot be copied from** (the page says so), and a press on a member paints the group it is in: the format goes to every shape
//! of the group, as `shape.format` does for a group.
//!
//! The window command is `format.painter` (`commands.rs`); the button, the key (Ctrl+Shift+P) and the control channel all reach it.

use diacraft_engine::json_object;
use diacraft_engine::{EngineError, Result};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::edit::{Cx, HIT_REACH};

/// What `shape.formatting` answers for a shape and `shape.format` takes: the fill and line, the weight and the pattern of the line, its two ends and their sizes, the corners, the
/// transparency of the fill and the line, and the cap and the compound type of the line (the fill's pattern is picked apart below: `shape.format` takes the hatches only).
const SHAPE_KEYS: [&str; 13] = [
    "fill",
    "line",
    "weight",
    "pattern",
    "begin_arrow",
    "end_arrow",
    "begin_arrow_size",
    "end_arrow_size",
    "rounding",
    "fill_transparency",
    "line_transparency",
    "line_cap",
    "compound",
];

/// What `shape.formatting` answers for a shape and `text.format` takes: the face, the size, the four styles, the colour, the alignment of the lines and of the block.
const TEXT_KEYS: [&str; 9] = ["font", "size", "bold", "italic", "underline", "strike", "color", "align", "valign"];

/// The most groups a press climbs through to the one that holds the shape pressed: a drawing's own nesting is far less, and a loop of parents (a bad file) ends.
const MAX_DEPTH: usize = 64;

/// What the painter holds: the look it picked up, and whether it stays on after a paint.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Painter {
    /// The parameters of `shape.format` and of `text.format` that make a shape look as the source did (neither holds `ids` or `page`).
    shape: Map<String, Value>,
    text: Map<String, Value>,
    /// The commands after those two that make a shape's gradients, shadow, reflection, glow, soft edges, bevel, 3-D rotation and sketch as the source's are, with their
    /// parameters (`ids` and `page` not among them).
    extra: Vec<(&'static str, Map<String, Value>)>,
    /// The shape the look was taken from, and its page.
    from: (u32, u32),
    /// A double click: the painter stays on after a paint, until Escape or another tool.
    keep: bool,
}

impl Painter {
    /// Whether the painter stays on after a paint.
    pub(crate) fn keeps(&self) -> bool {
        self.keep
    }

    /// The shape the look was taken from.
    pub(crate) fn source(&self) -> u32 {
        self.from.0
    }
}

/// `shape.formatting`'s look of one shape as the parameters of the two commands that set it. A key the look has no value for (a face the cells do not name: `null`) is left
/// out, so that a paint never writes a value the source did not show.
fn held_from(look: &Value) -> (Map<String, Value>, Map<String, Value>) {
    let pick = |keys: &[&str]| -> Map<String, Value> {
        json_object(keys.iter().filter_map(|k| look.get(*k).filter(|v| !v.is_null()).map(|v| ((*k).to_owned(), v.clone()))))
    };
    let mut shape = pick(&SHAPE_KEYS);
    // A hatch or stipple, or a solid fill, is a pattern `shape.format` takes (with the colour between its marks); a gradient the old way and a master are not.
    if look.get("fill_pattern").and_then(Value::as_u64).is_some_and(|n| (1..=24).contains(&n)) {
        for key in ["fill_pattern", "fill_background"] {
            if let Some(v) = look.get(key).filter(|v| !v.is_null()) {
                shape.insert(key.to_owned(), v.clone());
            }
        }
    }
    // DiaCraft's own styles are named by their ids, and the numbers they stand on are not sent beside them (`shape.format` refuses the two together). A custom end that is not one of them
    // names a master the painter cannot send, and is left as the target has it.
    for (number, named) in [("pattern", "dash_style"), ("begin_arrow", "begin_marker"), ("end_arrow", "end_marker")] {
        if let Some(id) = look.get(named).filter(|v| v.is_string()) {
            shape.remove(number);
            shape.insert(named.to_owned(), id.clone());
        } else if number != "pattern" && shape.get(number).and_then(Value::as_u64).is_some_and(|n| n > 45) {
            shape.remove(number);
        }
    }
    // A line that has no weight (a shape with no line) holds none: `shape.format` takes a weight above 0.
    if shape.get("weight").and_then(Value::as_f64).is_some_and(|w| w <= 0.0) {
        shape.remove("weight");
    }
    (shape, pick(&TEXT_KEYS))
}

/// The theme link `shape.formatting` gives for the effect `key` (`effects_theme`), where it gives one.
fn effect_theme<'a>(look: &'a Value, key: &str) -> Option<&'a Value> {
    look.get("effects_theme").and_then(|links| links.get(key)).filter(|link| link.is_object())
}

/// Whether a theme link names the cell `cell`.
fn names_cell(link: &Value, cell: &str) -> bool {
    link.get("cells").and_then(Value::as_array).is_some_and(|cells| cells.iter().any(|c| c.as_str() == Some(cell)))
}

/// The commands that give a shape the gradients, the shadow and the five effects the look has: a gradient the source paints is made again (`on`, its layout, angle and stops),
/// a shadow too, and a reflection, glow, soft edge, bevel and 3-D rotation; a source with no effect of one of them takes that effect away (the command's own way, `preset`
/// `none` or the bevel's two `none` sides). **The cells of the shadow and the effects that follow the theme on the source are the theme's call on the shape painted**
/// (`theme`), in place of the constants. A source with no gradient needs no command: the colour `shape.format` sets turns the target's gradient off.
fn extras_from(look: &Value) -> Vec<(&'static str, Map<String, Value>)> {
    let mut out = Vec::new();
    for (key, target) in [("gradient", "fill"), ("line_gradient", "line")] {
        let Some(g) = look.get(key).and_then(Value::as_object) else { continue };
        let mut params = Map::new();
        params.insert("target".to_owned(), json!(target));
        params.insert("on".to_owned(), json!(true));
        for from in ["direction", "angle", "rotate_with_shape", "stops"] {
            if let Some(v) = g.get(from) {
                params.insert(from.to_owned(), v.clone());
            }
        }
        out.push(("shape.gradient", params));
    }
    let mut shadow = Map::new();
    let link = look.get("shadow_theme").filter(|link| link.is_object());
    match look.get("shadow").and_then(Value::as_object) {
        Some(s) => {
            shadow.insert("on".to_owned(), json!(true));
            for (from, to) in [
                ("color", "color"),
                ("transparency", "transparency"),
                ("size", "size"),
                ("blur", "blur"),
                ("angle", "angle"),
                ("distance", "distance"),
            ] {
                if let Some(v) = s.get(from) {
                    shadow.insert(to.to_owned(), v.clone());
                }
            }
            // The cells the theme answers are the call on the shape painted, with the numbers it reads; the constants above go to the cells it does not answer.
            if let Some(link) = link {
                shadow.insert("theme".to_owned(), link.clone());
            }
        }
        // The source draws none. Where the theme is what says so, the shape painted asks the theme too; where the source says so itself, the shadow is taken away.
        None => match link.filter(|link| names_cell(link, "ShdwPattern")) {
            Some(link) => {
                shadow.insert("theme".to_owned(), link.clone());
            }
            None => {
                shadow.insert("on".to_owned(), json!(false));
            }
        },
    }
    out.push(("shape.shadow", shadow));
    out.extend(effects_from(look));
    out.extend(sketch_from(look).map(|params| ("shape.sketch", params)));
    out
}

/// The sketch's four amounts: the key `shape.formatting` and `shape.sketch` know each by, and its cell.
const SKETCH_AMOUNTS: [(&str, &str); 4] =
    [("amount", "SketchAmount"), ("line", "SketchLineChange"), ("fill", "SketchFillChange"), ("weight", "SketchLineWeight")];

/// What `shape.sketch` is sent to give a shape the source's sketch, with `only`, which keeps defaults and a new seed out. **A source that draws one**: the switch it
/// draws with is the shape painted's own constant, so it stays sketched when the drawing's switch or theme gives no sketch any more; each of the four amounts is sent as the source
/// takes it: the theme's call where the theme answers it (`theme`), else the value drawn, and one the source takes from a style is named in `from_style`, so that a shape that reads
/// the same from its own styles goes on reading them. **The seed is never sent**: `shape.sketch` with `only` and the switch on leaves the shape painted the seed it
/// holds, or gives it its first. **A source that draws none** sends the cells it holds (a switch held as off, its amounts) and no other, and one that holds none sends nothing.
fn sketch_from(look: &Value) -> Option<Map<String, Value>> {
    let non_empty = |key: &str| look.get(key).and_then(Value::as_object).filter(|cells| !cells.is_empty());
    let mut params = match non_empty("sketch") {
        Some(drawn) => {
            let link = effect_theme(look, "sketch");
            let held = look.get("sketch_held");
            let mut params = json_object(["on"].into_iter().filter_map(|key| drawn.get(key).map(|v| (key.to_owned(), v.clone()))));
            let mut from_style = Vec::new();
            for (key, cell) in SKETCH_AMOUNTS {
                if link.is_some_and(|link| names_cell(link, cell)) {
                    continue;
                }
                let Some(v) = drawn.get(key) else { continue };
                params.insert(key.to_owned(), v.clone());
                if held.and_then(|held| held.get(key)).is_none() {
                    from_style.push(json!(key));
                }
            }
            if !from_style.is_empty() {
                params.insert("from_style".to_owned(), Value::Array(from_style));
            }
            if let Some(link) = link {
                params.insert("theme".to_owned(), link.clone());
            }
            params
        }
        None => {
            let mut held = non_empty("sketch_held")?.clone();
            held.remove("seed");
            if held.is_empty() {
                return None;
            }
            held
        }
    };
    params.insert("only".to_owned(), json!(true));
    Some(params)
}

/// The commands that give a shape the five effects of `shape.formatting` (`reflection`, `glow`, `soft_edges`, `bevel` and `rotation_3d`) as the look has them, or take one away
/// where the source has none, with the theme link of each of the first four that has one (the 3-D rotation has no theme cell). A bevel's unknown profile (a
/// number the command has no word for) is left as the target has it, unless it is the top one and the theme answers it.
fn effects_from(look: &Value) -> Vec<(&'static str, Map<String, Value>)> {
    let mut out = Vec::with_capacity(5);
    for (key, command, fields) in [
        ("reflection", "shape.reflection", &["transparency", "size", "blur", "distance"][..]),
        ("glow", "shape.glow", &["colour", "size", "transparency"][..]),
        ("soft_edges", "shape.soft_edges", &["size"][..]),
    ] {
        let mut params = Map::new();
        match look.get(key).and_then(Value::as_object) {
            Some(effect) => {
                for field in fields {
                    if let Some(v) = effect.get(*field).filter(|v| !v.is_null()) {
                        params.insert((*field).to_owned(), v.clone());
                    }
                }
            }
            None => {
                params.insert("preset".to_owned(), json!("none"));
            }
        }
        if let Some(link) = effect_theme(look, key) {
            params.insert("theme".to_owned(), link.clone());
        }
        out.push((command, params));
    }
    let mut bevel = Map::new();
    let link = effect_theme(look, "bevel");
    if let Some(link) = link {
        bevel.insert("theme".to_owned(), link.clone());
    }
    match look.get("bevel").and_then(Value::as_object) {
        Some(b) => {
            // A profile number the command has no word for (8 and 12) cannot be sent: leave the target's bevel as it is.
            let named = |word: &str, kind: &str| b.get(kind).and_then(Value::as_u64).unwrap_or(0) == 0 || b.get(word).is_some_and(Value::is_string);
            let top = named("top", "top_type") || link.is_some_and(|link| names_cell(link, "BevelTopType"));
            if top && named("bottom", "bottom_type") {
                for (from, to) in [
                    ("top", "top"),
                    ("top_width", "top_width"),
                    ("top_height", "top_height"),
                    ("bottom", "bottom"),
                    ("bottom_width", "bottom_width"),
                    ("bottom_height", "bottom_height"),
                    ("depth_colour", "depth_colour"),
                    ("depth_size", "depth_size"),
                    ("contour_colour", "contour_colour"),
                    ("contour_size", "contour_size"),
                    ("material", "material"),
                    ("lighting", "lighting"),
                    ("lighting_angle", "lighting_angle"),
                ] {
                    if let Some(v) = b.get(from).filter(|v| !v.is_null()) {
                        bevel.insert(to.to_owned(), v.clone());
                    }
                }
                out.push(("shape.bevel", bevel));
            }
        }
        None => {
            bevel.insert("top".to_owned(), json!("none"));
            bevel.insert("bottom".to_owned(), json!("none"));
            out.push(("shape.bevel", bevel));
        }
    }
    let mut rotation = Map::new();
    match look.get("rotation_3d").and_then(Value::as_object) {
        Some(t) => {
            // `shape.rotation_3d` has no field for the type: a perspective above 0 gives the target type 2, and a source of another type cannot be made the same on a shape
            // whose type is 0. The angles and the other settings are copied as they are.
            for key in ["x", "y", "z", "perspective", "keep_text_flat", "distance_from_ground"] {
                if let Some(v) = t.get(key).filter(|v| !v.is_null()) {
                    rotation.insert(key.to_owned(), v.clone());
                }
            }
            out.push(("shape.rotation_3d", rotation));
        }
        None => {
            rotation.insert("preset".to_owned(), json!("none"));
            out.push(("shape.rotation_3d", rotation));
        }
    }
    out
}

fn bad(msg: impl Into<String>) -> EngineError {
    EngineError::BadParams { cmd: "format.painter".to_owned(), msg: msg.into() }
}

impl DiacraftApp {
    /// Whether the Format Painter is on.
    pub fn format_painter_on(&self) -> bool {
        self.ui.edit.painter.is_some()
    }

    /// Whether the painter stays on after a paint (a double click), `None` while it is off: for `window_state`.
    pub(crate) fn format_painter_state(&self) -> Option<Value> {
        self.ui.edit.painter.as_ref().map(|p| json!({"keep": p.keeps(), "from": p.source()}))
    }

    /// Whether the command `format.painter` can run now: it needs a shape to copy, and it can always be put down.
    pub(crate) fn format_painter_enabled(&self) -> std::result::Result<(), String> {
        if self.session().document().is_none() {
            Err("no document open".to_owned())
        } else if self.ui.edit.painter.is_none() && self.ui.edit.selection().is_empty() {
            Err("nothing is selected".to_owned())
        } else {
            Ok(())
        }
    }

    /// `format.painter`: picks the look of the first shape selected up (`on` true, or none while it is off), or puts the painter down (`on` false, or none while it
    /// is on); `keep` keeps it on after a paint; `to` paints those shapes with what it holds, as a press on each would.
    pub(crate) fn format_painter_command(&mut self, on: Option<bool>, keep: bool, to: Option<Vec<u32>>) -> Result<()> {
        if let Some(ids) = to {
            return self.paint_ids(&ids, keep);
        }
        let want = on.unwrap_or(!self.format_painter_on());
        if !want {
            self.ui.edit.painter = None;
            return Ok(());
        }
        self.pick_up(keep)
    }

    /// Picks the look of the first shape selected up. With more shapes selected the others are painted at once.
    fn pick_up(&mut self, keep: bool) -> Result<()> {
        let (page, ids) = self.selection_target("format.painter")?;
        let Some(&source) = ids.first() else { return Err(bad("nothing is selected")) };
        // The painter is a mode: a tool that was on is put down.
        self.set_tool(crate::edit::Tool::Pointer);
        self.ensure_scene(page);
        if self.ui.edit.scene().and_then(|s| s.get(source)).is_some_and(|item| item.parent.is_some()) {
            return Err(bad("the Format Painter cannot copy from a shape that is in a group: select the group, or a shape that is not in one"));
        }
        let answer = self.execute("shape.formatting", &json!({"ids": [source], "page": page}))?;
        let look = answer
            .get("shapes")
            .and_then(Value::as_array)
            .and_then(|shapes| shapes.first())
            .ok_or_else(|| bad("the shape has no formatting to copy"))?;
        let (shape, text) = held_from(look);
        let painter = Painter { shape, text, extra: extras_from(look), from: (source, page), keep };
        let others: Vec<u32> = ids.iter().copied().filter(|id| *id != source).collect();
        if others.is_empty() {
            self.ui.edit.painter = Some(painter);
            return Ok(());
        }
        // Source first, the others painted: no mode unless the button was double-clicked.
        self.paint(&painter, page, &others)?;
        self.ui.edit.painter = keep.then_some(painter);
        Ok(())
    }

    /// Paints `ids` of the page on view with what the painter holds, and puts it down unless it stays on.
    fn paint_ids(&mut self, ids: &[u32], keep: bool) -> Result<()> {
        let Some(painter) = self.ui.edit.painter.clone() else {
            return Err(bad("the Format Painter is not on: choose it first, with a shape selected, and then paint"));
        };
        let page = self.current_page().ok_or_else(|| bad("no document open"))?;
        self.paint(&painter, page, ids)?;
        if !(keep || painter.keeps()) {
            self.ui.edit.painter = None;
        }
        Ok(())
    }

    /// One `command.batch`: `shape.format`, `text.format`, the gradients, the shadow, the five effects and the sketch of `ids` with the look held, as one undo step. A look
    /// with nothing in one of them leaves it out.
    fn paint(&mut self, painter: &Painter, page: u32, ids: &[u32]) -> Result<()> {
        let mut steps: Vec<Value> = Vec::with_capacity(11);
        let own = [("shape.format", &painter.shape), ("text.format", &painter.text)];
        let extra = painter.extra.iter().map(|(command, held)| (*command, held));
        for (command, held) in own.into_iter().chain(extra) {
            if held.is_empty() {
                continue;
            }
            let mut params = held.clone();
            params.insert("ids".to_owned(), json!(ids));
            params.insert("page".to_owned(), json!(page));
            steps.push(json!({"command": command, "params": params}));
        }
        if steps.is_empty() {
            return Err(bad("the shape has no formatting to copy"));
        }
        self.execute("command.batch", &json!({"commands": steps, "label": "Paste Format"})).map(|_| ())
    }

    /// A press on the drawing area while the painter is on: the shape under the pointer (the group it is in, as a group is painted whole) is painted; a press on the
    /// bare page changes nothing. **The press is the painter's either way**, so no drag, no rubber band and no selection start under it.
    pub(crate) fn paint_press(&mut self, cx: &Cx, p: crate::edit::geom::P) {
        let Some(scene) = self.ui.edit.scene() else { return };
        let Some(mut target) = scene.hit(p, cx.reach(HIT_REACH)).map(|item| item.id) else { return };
        for _ in 0..MAX_DEPTH {
            match scene.get(target).and_then(|item| item.parent) {
                Some(parent) => target = parent,
                None => break,
            }
        }
        if let Err(e) = self.paint_ids(&[target], false) {
            self.set_notice(&e.to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn a_look_is_split_between_the_two_commands_and_leaves_out_what_it_has_no_value_for() {
        let look = json!({
            "id": 3, "fill": "#cfe2f3", "line": "none", "weight": 0.0, "pattern": 1, "begin_arrow": 0, "end_arrow": 4, "begin_arrow_size": 2, "end_arrow_size": 5, "rounding": 0.1,
            "font": null, "size": 12.0, "bold": true, "italic": false, "underline": false, "strike": false, "color": "#000000", "align": "center", "valign": "middle",
        });
        let (shape, text) = held_from(&look);
        assert_eq!(shape.get("fill"), Some(&json!("#cfe2f3")));
        assert_eq!(shape.get("line"), Some(&json!("none")), "a line that paints nothing is held, so that it is painted away");
        assert!(!shape.contains_key("weight"), "a weight of 0 is not one `shape.format` takes: {shape:?}");
        assert_eq!(shape.get("end_arrow"), Some(&json!(4)));
        assert_eq!(
            (shape.get("begin_arrow_size"), shape.get("end_arrow_size")),
            (Some(&json!(2)), Some(&json!(5))),
            "the size of a line end is carried too"
        );
        assert!(!shape.contains_key("id"), "the shape's own id is not a formatting: {shape:?}");
        assert!(!text.contains_key("font"), "a face the cells do not name is not copied: {text:?}");
        assert_eq!(text.get("bold"), Some(&json!(true)));
        assert_eq!(text.get("valign"), Some(&json!("middle")));
        assert_eq!(text.len(), 8);
    }

    #[test]
    fn a_hatch_a_transparency_a_gradient_and_a_shadow_are_held_and_a_missing_shadow_is_painted_away() {
        let look = json!({
            "fill": "#336699", "line": "#cc0000", "weight": 1.5, "pattern": 1, "fill_transparency": 25.0, "line_transparency": 10.0, "line_cap": "square", "compound": "double",
            "fill_pattern": 6, "fill_background": "#ffff00",
            "gradient": {"direction": 0, "kind": "linear", "origin": "", "angle": 90.0, "rotate_with_shape": true, "stops": [{"position": 0.0, "color": "#ff0000", "transparency": 0.0}]},
            "line_gradient": null,
            "shadow": {"color": "#000000", "transparency": 60.0, "size": 100.0, "blur": 4.0, "angle": 45.0, "distance": 4.0, "kind": 1},
        });
        let (shape, _) = held_from(&look);
        assert_eq!(shape.get("fill_pattern"), Some(&json!(6)));
        assert_eq!(shape.get("fill_background"), Some(&json!("#ffff00")));
        assert_eq!((shape.get("line_cap"), shape.get("compound")), (Some(&json!("square")), Some(&json!("double"))));
        assert_eq!(shape.get("fill_transparency"), Some(&json!(25.0)));
        let extra = extras_from(&look);
        assert_eq!(
            extra.iter().map(|(c, _)| *c).collect::<Vec<_>>(),
            ["shape.gradient", "shape.shadow", "shape.reflection", "shape.glow", "shape.soft_edges", "shape.bevel", "shape.rotation_3d"],
            "no gradient of the line to make; a source with no effect of the five takes each of them away"
        );
        assert_eq!(extra[0].1.get("target"), Some(&json!("fill")));
        assert_eq!(extra[0].1.get("stops").map(|s| s.as_array().map(Vec::len)), Some(Some(1)));
        assert_eq!(extra[1].1.get("angle"), Some(&json!(45.0)));
        // A source with no shadow and no effect of the five: each is taken away. A legacy pattern the commands do not take is left out.
        let plain = json!({"fill": "#ffffff", "fill_pattern": 30, "gradient": null, "line_gradient": null, "shadow": null});
        let (shape, _) = held_from(&plain);
        assert!(!shape.contains_key("fill_pattern"));
        let commands = extras_from(&plain);
        assert_eq!(
            commands.iter().map(|(c, _)| *c).collect::<Vec<_>>(),
            ["shape.shadow", "shape.reflection", "shape.glow", "shape.soft_edges", "shape.bevel", "shape.rotation_3d"]
        );
        assert_eq!(commands[0].1, json!({"on": false}).as_object().cloned().unwrap_or_default());
        assert_eq!(commands[1].1.get("preset"), Some(&json!("none")), "no reflection");
        assert_eq!(commands[2].1.get("preset"), Some(&json!("none")), "no glow");
        assert_eq!(commands[3].1.get("preset"), Some(&json!("none")), "no soft edges");
        assert_eq!(commands[4].1, json!({"top": "none", "bottom": "none"}).as_object().cloned().unwrap_or_default(), "no bevel");
        assert_eq!(commands[5].1.get("preset"), Some(&json!("none")), "no 3-D rotation");
    }

    /// The switch the source draws with is sent as a value and its seed never, and each amount as the source takes it: one it holds as its value, one it takes from a
    /// style named in `from_style`, one the theme answers in the theme link. A source that draws none paints what it holds as off.
    #[test]
    fn the_sketch_a_source_draws_is_sent_as_it_takes_each_amount_and_a_source_that_draws_none_writes_what_it_holds() {
        let sketched = |look: &Value| extras_from(look).into_iter().find(|(c, _)| *c == "shape.sketch").map(|(_, p)| Value::Object(p));
        let six = json!({"on": true, "amount": 4.0, "line": 20.0, "fill": 20.0, "weight": 0.0, "seed": 0.0});
        // The source follows its style and holds no cell: the amounts are the style's.
        assert_eq!(
            sketched(&json!({ "sketch": six })),
            Some(json!({"on": true, "amount": 4.0, "line": 20.0, "fill": 20.0, "weight": 0.0,
                "from_style": ["amount", "line", "fill", "weight"], "only": true}))
        );
        // An amount the source holds itself is its own value.
        let held = json!({"sketch": six, "sketch_held": {"on": true, "amount": 4.0}});
        assert_eq!(
            sketched(&held),
            Some(json!({"on": true, "amount": 4.0, "line": 20.0, "fill": 20.0, "weight": 0.0,
                "from_style": ["line", "fill", "weight"], "only": true}))
        );
        // An amount the theme answers is no value: the link says so, held or not.
        let link = json!({"cells": ["SketchAmount", "SketchLineChange", "SketchFillChange"], "quick": {"QuickStyleEffectsMatrix": 1}});
        let themed = json!({"sketch": six, "sketch_held": {"amount": 4.0}, "effects_theme": {"sketch": link}});
        assert_eq!(sketched(&themed), Some(json!({"on": true, "weight": 0.0, "from_style": ["weight"], "theme": link, "only": true})));
        // A switch held as off is painted too, and alone. A seed the source holds is not sent, and a source that holds a seed and nothing else sends nothing.
        assert_eq!(sketched(&json!({"sketch": null, "sketch_held": {"on": false}})), Some(json!({"on": false, "only": true})));
        assert_eq!(sketched(&json!({"sketch": null, "sketch_held": {"on": false, "seed": 21386.0}})), Some(json!({"on": false, "only": true})));
        assert_eq!(sketched(&json!({"sketch": null, "sketch_held": {"seed": 21386.0}})), None);
        assert_eq!(
            sketched(&json!({"sketch": {"on": true, "amount": 4.0, "seed": 21386.0}})).and_then(|sent| sent.get("seed").cloned()),
            None,
            "the source's seed is never sent"
        );
        // The source draws none and holds nothing: nothing is sent.
        assert_eq!(sketched(&json!({"sketch": null})), None);
        assert_eq!(sketched(&json!({"sketch": null, "sketch_held": {}})), None);
    }

    /// A shadow the source takes from the theme is sent with its link; one set by hand is constants.
    #[test]
    fn a_shadow_that_follows_the_theme_is_sent_with_its_link_and_one_set_by_hand_is_not() {
        let shadow = json!({"color": "#203040", "transparency": 60.0, "size": 100.0, "blur": 3.0, "angle": 45.0, "distance": 2.0, "kind": 1});
        let link = json!({"cells": ["ShdwPattern", "ShapeShdwBlur"], "quick": {"QuickStyleEffectsMatrix": 1, "QuickStyleShadowColor": 100}});
        let params = |look: &Value| extras_from(look).into_iter().find(|(c, _)| *c == "shape.shadow").map(|(_, p)| p).unwrap_or_default();
        let themed = params(&json!({"shadow": shadow, "shadow_theme": link}));
        assert_eq!(themed.get("theme"), Some(&link));
        assert_eq!(themed.get("on"), Some(&json!(true)));
        assert_eq!(themed.get("blur"), Some(&json!(3.0)), "the constants go with the link: the cells the theme does not answer take them");
        let by_hand = params(&json!({"shadow": shadow}));
        assert!(!by_hand.contains_key("theme"), "{by_hand:?}");
        // A source with no shadow takes the shadow away, unless it is the theme that gives none: then the shape painted asks the theme too.
        assert_eq!(params(&json!({"shadow": null})), json!({"on": false}).as_object().cloned().unwrap_or_default());
        assert_eq!(params(&json!({"shadow": null, "shadow_theme": link})), json!({"theme": link}).as_object().cloned().unwrap_or_default());
        let colour_only = json!({"cells": ["ShdwForegnd"], "quick": {}});
        assert_eq!(params(&json!({"shadow": null, "shadow_theme": colour_only})), json!({"on": false}).as_object().cloned().unwrap_or_default());
    }

    /// Each effect's theme link goes with its command, drawn or not; the 3-D rotation has no theme cell.
    #[test]
    fn each_effect_that_follows_the_theme_is_sent_with_its_link() {
        let link = |cell: &str| json!({"cells": [cell], "quick": {"QuickStyleEffectsMatrix": 1}});
        let look = json!({
            "glow": {"colour": "#336699", "size": 8.0, "transparency": 25.0},
            "bevel": {"top": null, "top_type": 8, "bottom": "none", "bottom_type": 0},
            "effects_theme": {
                "glow": link("GlowSize"), "reflection": link("ReflectionSize"), "soft_edges": link("SoftEdgesSize"), "bevel": link("BevelTopType"),
            },
        });
        let sent = effects_from(&look);
        let params = |name: &str| sent.iter().find(|(c, _)| *c == name).map(|(_, p)| p);
        assert_eq!(params("shape.glow").and_then(|p| p.get("theme")), Some(&link("GlowSize")), "drawn");
        assert_eq!(params("shape.glow").and_then(|p| p.get("size")), Some(&json!(8.0)));
        assert_eq!(params("shape.reflection").and_then(|p| p.get("theme")), Some(&link("ReflectionSize")), "not drawn");
        assert_eq!(params("shape.soft_edges").and_then(|p| p.get("theme")), Some(&link("SoftEdgesSize")));
        // A profile with no word that the theme answers needs none: the call is written.
        assert_eq!(params("shape.bevel").and_then(|p| p.get("theme")), Some(&link("BevelTopType")), "{sent:?}");
        assert!(params("shape.bevel").is_some_and(|p| !p.contains_key("top")), "{sent:?}");
        assert!(params("shape.rotation_3d").is_some_and(|p| !p.contains_key("theme")), "{sent:?}");
    }

    #[test]
    fn the_five_effects_map_to_their_commands_and_an_unknown_bevel_profile_is_left_alone() {
        let look = json!({
            "reflection": {"transparency": 30.0, "size": 40.0, "blur": 4.0, "distance": 4.0},
            "glow": {"colour": "#336699", "size": 8.0, "transparency": 25.0},
            "soft_edges": {"size": 5.0},
            "bevel": {
                "top": "round", "top_type": 1, "top_width": 6.0, "top_height": 6.0,
                "bottom": "none", "bottom_type": 0, "bottom_width": 0.0, "bottom_height": 0.0,
                "depth_colour": "#ffffff", "depth_size": 0.0, "contour_colour": "#000000", "contour_size": 0.0,
                "material": null, "lighting": null, "lighting_angle": 0.0,
            },
            "rotation_3d": {"type": 2, "x": 20.0, "y": 10.0, "z": 90.0, "perspective": 30.0, "keep_text_flat": true, "distance_from_ground": 36.0},
        });
        let extra = extras_from(&look);
        let params = |name: &str| extra.iter().find(|(c, _)| *c == name).map(|(_, p)| p);
        assert_eq!(params("shape.reflection").and_then(|p| p.get("size")), Some(&json!(40.0)));
        assert_eq!(params("shape.glow").and_then(|p| p.get("colour")), Some(&json!("#336699")));
        assert_eq!(params("shape.soft_edges").and_then(|p| p.get("size")), Some(&json!(5.0)));
        let bevel = params("shape.bevel").unwrap_or_else(|| panic!("a bevel"));
        assert_eq!((bevel.get("top"), bevel.get("top_width")), (Some(&json!("round")), Some(&json!(6.0))));
        assert_eq!(bevel.get("bottom"), Some(&json!("none")));
        assert!(!bevel.contains_key("top_type") && !bevel.contains_key("material"), "the words are sent, not the numbers: {bevel:?}");
        let rotation = params("shape.rotation_3d").unwrap_or_else(|| panic!("a rotation"));
        assert_eq!(rotation.get("perspective"), Some(&json!(30.0)));
        assert!(!rotation.contains_key("type"), "the command takes no type: {rotation:?}");
        // A profile the command has no word for (8 and 12): the target's bevel is left as it is.
        let unknown = json!({"bevel": {"top": null, "top_type": 8, "bottom": "none", "bottom_type": 0}});
        assert!(!effects_from(&unknown).iter().any(|(c, _)| *c == "shape.bevel"));
    }
}
