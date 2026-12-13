//! What the theme functions read from a theme part besides its colours and scheme numbers:
//! `vt:bkgnd`, the colour and style variants, the lists of `a:fmtScheme` and `vt:fmtConnectorScheme`, and the reference app's line, fill and font
//! extensions. The bytes stay verbatim in the model; this is a view of them (`diacraft_doc::ThemeEntries`).
//!
//! **Found by name, as R7 asks:** each extension is an `a:ext` in an `a:extLst`, and its child is found by its element name in the
//! namespace of `vt:`, never by the `uri`. **A slot that cannot be read is left unread and counted** ([`Tally::unread`]); a list position
//! that cannot be read keeps its place (`None`), so that an entry number still names the entry it names. **Every list is capped** at
//! `MAX_THEME_ENTRIES` (stops at `MAX_THEME_STOPS`, modifiers at `MAX_THEME_MODIFIERS`) and the cut is counted ([`Tally::capped`]), so a part
//! of 4 MiB cannot make a view larger than itself. Nothing recurses: the tree is walked a fixed number of levels.

use std::cell::Cell;

use diacraft_color::{ColorTransform, Rgba, SchemeSlot};
use diacraft_doc::{
    BevelEntry, CameraEntry, ColourVariant, EffectEntry, FillEntry, FillProps, FillToRect, FontProps, GlowEntry, GradientEntry, GradientKind,
    LightRigEntry, LineEntry, LineEx, MAX_THEME_ENTRIES, MAX_THEME_MODIFIERS, MAX_THEME_STOPS, ReflectionEntry, Rotation3d, Scene3dEntry,
    ShadowEntry, Shape3dEntry, SketchEntry, StyleLists, StyleVariant, ThemeBase, ThemeColour, ThemeEntries, ThemeStop, VarStyle,
};
use diacraft_opc::xml::El;

use crate::ns::Scope;
use crate::theme::{NS_VT, NS_VT_PLACEHOLDER, colour, hex6};
use crate::theme_names::{BEVEL_PRESETS, CAMERA_PRESETS, LIGHT_DIRECTIONS, LIGHT_RIGS, MATERIALS};

/// How many `a:ext` children of one holder are looked through: a real holder has up to eight, and a hostile one a million.
const MAX_EXT_CHILDREN: usize = 4096;

/// What reading left undone: counted, and warned of by the caller. Counters are cells so that a reader can hold the tally in two places at once
/// (a list reader and the closure that reads each of its items).
#[derive(Debug, Default)]
pub(crate) struct Tally {
    unread: Cell<usize>,
    capped: Cell<usize>,
    unknown: Cell<usize>,
}

impl Tally {
    /// Slots (a list position, a variant, `vt:bkgnd`) that were there and could not be read.
    pub(crate) fn unread(&self) -> usize {
        self.unread.get()
    }

    /// Lists, stop lists or modifier lists that were cut at their cap.
    pub(crate) fn capped(&self) -> usize {
        self.capped.get()
    }

    /// Names the schema does not list, kept as the text they are.
    pub(crate) fn unknown_names(&self) -> usize {
        self.unknown.get()
    }

    fn unknown_name_if(&self, is_unknown: bool) {
        self.unknown.set(self.unknown.get().saturating_add(usize::from(is_unknown)));
    }

    fn unread_if(&self, is_none: bool) {
        self.unread.set(self.unread.get().saturating_add(usize::from(is_none)));
    }

    fn cut(&self) {
        self.capped.set(self.capped.get().saturating_add(1));
    }
}

/// The children of the `a:ext`s of `holder`'s `a:extLst`s that are in the vocabulary of `vt:`, in order, up to [`MAX_EXT_CHILDREN`].
fn vt_children<'a>(holder: &'a El, holder_scope: &Scope) -> Vec<&'a El> {
    let mut out = Vec::new();
    for list in holder.children_named("extLst") {
        let lsc = holder_scope.enter(list);
        for ext in list.children_named("ext") {
            let xsc = lsc.enter(ext);
            for child in ext.elements() {
                if out.len() >= MAX_EXT_CHILDREN {
                    return out;
                }
                let csc = xsc.enter(child);
                if matches!(csc.uri_of_element(child).as_deref(), Some(NS_VT | NS_VT_PLACEHOLDER)) {
                    out.push(child);
                }
            }
        }
    }
    out
}

fn named<'a>(children: &[&'a El], local: &str) -> Option<&'a El> {
    children.iter().copied().find(|c| c.is(local))
}

/// The entries of `themeElements` (`elements_scope` is the scope inside it); the colour extensions are in its `a:clrScheme`.
pub(crate) fn read_entries(elements: &El, elements_scope: &Scope, tally: &Tally) -> ThemeEntries {
    let mut entries = ThemeEntries::default();
    if let Some(scheme) = elements.child("clrScheme") {
        let ssc = elements_scope.enter(scheme);
        let ext = vt_children(scheme, &ssc);
        if let Some(bkgnd) = named(&ext, "bkgnd") {
            entries.background = colour(bkgnd);
            tally.unread_if(entries.background.is_none());
        }
        if let Some(list) = named(&ext, "variationClrSchemeLst") {
            entries.colour_variants = capped(list.children_named("variationClrScheme"), tally, |v| colour_variant(v, tally));
        }
    }
    if let Some(fmt) = elements.child("fmtScheme") {
        entries.effect = style_lists(fmt, tally);
    }
    let ext = vt_children(elements, elements_scope);
    if let Some(connector) = named(&ext, "fmtConnectorScheme") {
        entries.connector = style_lists(connector, tally);
    }
    if let Some(styles) = named(&ext, "lineStyles") {
        entries.connector_line_ex = line_ex_list(styles, "fmtConnectorSchemeLineStyles", tally);
        entries.line_ex = line_ex_list(styles, "fmtSchemeLineStyles", tally);
    }
    if let Some(fills) = named(&ext, "fillStyles") {
        entries.fill_props = capped(fills.children_named("fillProps"), tally, |p| Some(FillProps { pattern: opt_u32(p, "pattern")? }));
    }
    if let Some(group) = named(&ext, "fontStylesGroup") {
        entries.connector_fonts = font_list(group, "connectorFontStyles", tally);
        entries.fonts = font_list(group, "fontStyles", tally);
    }
    if let Some(list) = named(&ext, "variationStyleSchemeLst") {
        entries.style_variants = capped(list.children_named("variationStyleScheme"), tally, |v| style_variant(v, tally));
    }
    entries
}

/// Reads up to [`MAX_THEME_ENTRIES`] items with `read`, keeping the place of one that cannot be read, and counting the unread and the cut.
fn capped<'a, T>(items: impl Iterator<Item = &'a El>, tally: &Tally, mut read: impl FnMut(&'a El) -> Option<T>) -> Vec<Option<T>> {
    let mut out = Vec::new();
    for item in items {
        if out.len() >= MAX_THEME_ENTRIES {
            tally.cut();
            break;
        }
        let read = read(item);
        tally.unread_if(read.is_none());
        out.push(read);
    }
    out
}

// ---- numbers ----------------------------------------------------------------------------------------------------------------

/// An attribute that may be absent (`Some(None)`) but, when there, must be a plain whole number: `None` for a bad one.
fn opt_u32(el: &El, name: &str) -> Option<Option<u32>> {
    match el.attr(name) {
        None => Some(None),
        Some(t) => plain(t).and_then(|n| u32::try_from(n).ok()).map(Some),
    }
}

/// As [`opt_i64`] for a value the schema holds to zero or more: a sign is not read.
fn opt_plain(el: &El, name: &str) -> Option<Option<i64>> {
    match el.attr(name) {
        None => Some(None),
        Some(t) => plain(t).map(Some),
    }
}

fn opt_i64(el: &El, name: &str) -> Option<Option<i64>> {
    match el.attr(name) {
        None => Some(None),
        Some(t) => signed(t).map(Some),
    }
}

/// Digits only, no sign and no blank, up to 18 of them.
fn plain(text: &str) -> Option<i64> {
    if text.is_empty() || text.len() > 18 || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

fn signed(text: &str) -> Option<i64> {
    match text.strip_prefix('-') {
        Some(rest) => plain(rest).map(|n| -n),
        None => plain(text),
    }
}

/// A Boolean as XML Schema writes it.
fn boolean(text: &str) -> Option<bool> {
    match text {
        "1" | "true" => Some(true),
        "0" | "false" => Some(false),
        _ => None,
    }
}

// ---- colours ----------------------------------------------------------------------------------------------------------------

/// The seven modifiers that applies, by the name a part spells them.
fn modifier(name: &str, value: i32) -> Option<ColorTransform> {
    Some(match name {
        "tint" => ColorTransform::Tint(value),
        "shade" => ColorTransform::Shade(value),
        "lumMod" => ColorTransform::LumMod(value),
        "lumOff" => ColorTransform::LumOff(value),
        "satMod" => ColorTransform::SatMod(value),
        "satOff" => ColorTransform::SatOff(value),
        "alpha" => ColorTransform::Alpha(value),
        _ => return None,
    })
}

/// A colour element (`a:srgbClr`, `a:sysClr`, `a:schemeClr`) with its modifiers. `None` for any other element, and for one whose colour or
/// whose modifier's value cannot be read: what the colour would be is not guessed.
fn colour_element(el: &El, tally: &Tally) -> Option<ThemeColour> {
    let base = if el.is("srgbClr") {
        ThemeBase::Rgb(hex6(el.attr("val")?)?)
    } else if el.is("sysClr") {
        ThemeBase::Rgb(sys_colour(el)?)
    } else if el.is("schemeClr") {
        ThemeBase::Slot(SchemeSlot::from_xml(el.attr("val")?)?)
    } else {
        return None;
    };
    let mut modifiers = Vec::new();
    for m in el.elements() {
        let Some(kind) = ["tint", "shade", "lumMod", "lumOff", "satMod", "satOff", "alpha"].into_iter().find(|n| m.is(n)) else { continue };
        let value = i32::try_from(signed(m.attr("val")?)?).ok()?;
        if modifiers.len() >= MAX_THEME_MODIFIERS {
            tally.cut();
            break;
        }
        modifiers.extend(modifier(kind, value));
    }
    Some(ThemeColour { base, modifiers })
}

/// `a:sysClr`'s colour: its `lastClr`, else the two system colours a theme names.
fn sys_colour(el: &El) -> Option<Rgba> {
    if let Some(rgb) = el.attr("lastClr").and_then(hex6) {
        return Some(rgb);
    }
    match el.attr("val")? {
        "windowText" => Some(Rgba::BLACK),
        "window" => Some(Rgba::WHITE),
        _ => None,
    }
}

/// The colour a container (`a:solidFill`, `a:gs`, `vt:color`) holds: its first element child, which must be a colour.
fn colour_in(container: &El, tally: &Tally) -> Option<ThemeColour> {
    colour_element(container.elements().next()?, tally)
}

// ---- the lists of a scheme --------------------------------------------------------------------------------------------------

fn style_lists(scheme: &El, tally: &Tally) -> StyleLists {
    let mut lists = StyleLists::default();
    if let Some(list) = scheme.child("fillStyleLst") {
        lists.fills = capped(list.elements(), tally, |e| fill_entry(e, tally));
    }
    if let Some(list) = scheme.child("lnStyleLst") {
        lists.lines = capped(list.children_named("ln"), tally, |e| line_entry(e, tally));
    }
    if let Some(list) = scheme.child("effectStyleLst") {
        lists.effects = capped(list.children_named("effectStyle"), tally, |e| effect_entry(e, tally));
    }
    lists
}

/// A fill: `a:solidFill`, `a:gradFill`, `a:noFill`, and the rest as `Other` (MS-VSDX says to ignore them).
fn fill_entry(el: &El, tally: &Tally) -> Option<FillEntry> {
    if el.is("solidFill") {
        return colour_in(el, tally).map(FillEntry::Solid);
    }
    if el.is("noFill") {
        return Some(FillEntry::NoFill);
    }
    if !el.is("gradFill") {
        return Some(FillEntry::Other);
    }
    let mut stops = Vec::new();
    for gs in el.child("gsLst")?.children_named("gs") {
        if stops.len() >= MAX_THEME_STOPS {
            tally.cut();
            break;
        }
        let pos = plain(gs.attr("pos")?)? as f64 / 100_000.0;
        stops.push(ThemeStop { pos, colour: colour_in(gs, tally)? });
    }
    let kind = if let Some(lin) = el.child("lin") {
        GradientKind::Linear { degrees: opt_i64(lin, "ang")?.unwrap_or(0) as f64 / 60_000.0 }
    } else if let Some(path) = el.child("path") {
        // The focus rectangle, kept for the origin it picks and for a theme written again; an inset that is no number leaves the entry
        // unread, as `a:lin`'s angle does.
        let focus = match path.child("fillToRect") {
            Some(r) => {
                let inset = |name: &str| opt_i64(r, name).map(|v| v.unwrap_or(0));
                Some(FillToRect { l: inset("l")?, t: inset("t")?, r: inset("r")?, b: inset("b")? })
            }
            None => None,
        };
        match path.attr("path") {
            Some("circle") => GradientKind::Circle { focus },
            Some("rect") => GradientKind::Rect { focus },
            Some("shape") => GradientKind::Shape { focus },
            _ => GradientKind::Unstated,
        }
    } else {
        GradientKind::Unstated
    };
    Some(FillEntry::Gradient(GradientEntry { stops, kind, rotate_with_shape: el.attr("rotWithShape").and_then(boolean) }))
}

/// An `a:ln` of the line list.
fn line_entry(el: &El, tally: &Tally) -> Option<LineEntry> {
    let fill = match el.elements().find(|c| ["solidFill", "gradFill", "noFill", "pattFill"].iter().any(|n| c.is(n))) {
        Some(f) => Some(fill_entry(f, tally)?),
        None => None,
    };
    Some(LineEntry {
        width_emu: opt_i64(el, "w")?,
        cap: el.attr("cap").map(str::to_owned),
        compound: el.attr("cmpd").map(str::to_owned),
        dash: el.child("prstDash").and_then(|d| d.attr("val")).map(str::to_owned),
        fill,
    })
}

/// An `a:effectStyle`: its outer shadow, with its scales and skews (reads `kx` and `sy`), whether it has an inner one, and the glow, soft
/// edge, reflection, 3-D scene and 3-D shape. A shadow that cannot be read leaves the whole entry unread, as it always has. Any other of them
/// that cannot be read is left out and counted, and the rest of the entry stays: what the theme functions read of the entry does not hang on it.
fn effect_entry(el: &El, tally: &Tally) -> Option<EffectEntry> {
    let mut entry = EffectEntry::default();
    if let Some(list) = el.child("effectLst") {
        if let Some(s) = list.child("outerShdw") {
            entry.outer_shadow = Some(shadow_entry(s, tally)?);
        }
        entry.has_inner_shadow = list.child("innerShdw").is_some();
        entry.glow = optional(list.child("glow"), tally, |g| glow_entry(g, tally)).map(Box::new);
        entry.soft_edge_emu = optional(list.child("softEdge"), tally, |s| plain(s.attr("rad")?));
        entry.reflection = optional(list.child("reflection"), tally, reflection_entry).map(Box::new);
    }
    entry.scene3d = optional(el.child("scene3d"), tally, |s| scene3d_entry(s, tally)).map(Box::new);
    entry.sp3d = optional(el.child("sp3d"), tally, |s| shape_3d_entry(s, tally)).map(Box::new);
    Some(entry)
}

/// An element that may be there: read with `read` when it is. One that cannot be read is left out and counted.
fn optional<'a, T>(el: Option<&'a El>, tally: &Tally, read: impl FnOnce(&'a El) -> Option<T>) -> Option<T> {
    let read = read(el?);
    tally.unread_if(read.is_none());
    read
}

fn shadow_entry(s: &El, tally: &Tally) -> Option<ShadowEntry> {
    let scale = |name: &str| opt_i64(s, name).map(|v| v.map_or(1.0, |n| n as f64 / 100_000.0));
    Some(ShadowEntry {
        blur_emu: opt_i64(s, "blurRad")?.unwrap_or(0),
        dist_emu: opt_i64(s, "dist")?.unwrap_or(0),
        dir: opt_i64(s, "dir")?.unwrap_or(0),
        scale_x: scale("sx")?,
        scale_y: scale("sy")?,
        skew_x: opt_i64(s, "kx")?.unwrap_or(0),
        skew_y: opt_i64(s, "ky")?.unwrap_or(0),
        colour: colour_in(s, tally)?,
    })
}

fn glow_entry(el: &El, tally: &Tally) -> Option<GlowEntry> {
    Some(GlowEntry { radius_emu: opt_plain(el, "rad")?.unwrap_or(0), colour: colour_in(el, tally)? })
}

fn reflection_entry(el: &El) -> Option<ReflectionEntry> {
    let default = ReflectionEntry::default();
    let positive = |name: &str, or: i64| opt_plain(el, name).map(|v| v.unwrap_or(or));
    let any = |name: &str, or: i64| opt_i64(el, name).map(|v| v.unwrap_or(or));
    Some(ReflectionEntry {
        blur_emu: positive("blurRad", default.blur_emu)?,
        start_alpha: positive("stA", default.start_alpha)?,
        start_pos: positive("stPos", default.start_pos)?,
        end_alpha: positive("endA", default.end_alpha)?,
        end_pos: positive("endPos", default.end_pos)?,
        dist_emu: positive("dist", default.dist_emu)?,
        dir: positive("dir", default.dir)?,
        fade_dir: positive("fadeDir", default.fade_dir)?,
        scale_x: any("sx", default.scale_x)?,
        scale_y: any("sy", default.scale_y)?,
        skew_x: any("kx", default.skew_x)?,
        skew_y: any("ky", default.skew_y)?,
        align: el.attr("algn").map_or(default.align, str::to_owned),
        rotate_with_shape: match el.attr("rotWithShape") {
            None => default.rotate_with_shape,
            Some(t) => boolean(t)?,
        },
    })
}

/// A name of one of the schema's lists, as text. One the list does not hold is kept as it is and counted: it is never turned into a number.
fn name_of(text: &str, known: &[&str], tally: &Tally) -> String {
    tally.unknown_name_if(!known.contains(&text));
    text.to_owned()
}

/// The `a:rot` of a camera or light rig: absent (`Some(None)`), or there with all three angles (`None` otherwise).
fn rotation(holder: &El) -> Option<Option<Rotation3d>> {
    let Some(rot) = holder.child("rot") else { return Some(None) };
    let angle = |name: &str| plain(rot.attr(name)?);
    Some(Some(Rotation3d { lat: angle("lat")?, lon: angle("lon")?, rev: angle("rev")? }))
}

fn scene3d_entry(el: &El, tally: &Tally) -> Option<Scene3dEntry> {
    let camera = el.child("camera")?;
    let light = el.child("lightRig")?;
    let (preset, rig, direction) = (camera.attr("prst")?, light.attr("rig")?, light.attr("dir")?);
    let (camera_turn, light_turn) = (rotation(camera)?, rotation(light)?);
    Some(Scene3dEntry {
        camera: CameraEntry { preset: name_of(preset, CAMERA_PRESETS, tally), rotation: camera_turn },
        light_rig: LightRigEntry {
            rig: name_of(rig, LIGHT_RIGS, tally),
            direction: name_of(direction, LIGHT_DIRECTIONS, tally),
            rotation: light_turn,
        },
    })
}

fn bevel_entry(el: &El, tally: &Tally) -> Option<BevelEntry> {
    let side = |name: &str| opt_plain(el, name).map(|v| v.unwrap_or(76_200));
    Some(BevelEntry {
        width_emu: side("w")?,
        height_emu: side("h")?,
        preset: el.attr("prst").map_or_else(|| "circle".to_owned(), |p| name_of(p, BEVEL_PRESETS, tally)),
    })
}

fn shape_3d_entry(el: &El, tally: &Tally) -> Option<Shape3dEntry> {
    let (contour_width_emu, extrusion_height_emu, z_emu) = (opt_plain(el, "contourW")?, opt_plain(el, "extrusionH")?, opt_i64(el, "z")?);
    Some(Shape3dEntry {
        material: el.attr("prstMaterial").map(|m| name_of(m, MATERIALS, tally)),
        contour_width_emu,
        extrusion_height_emu,
        z_emu,
        bevel_top: optional(el.child("bevelT"), tally, |b| bevel_entry(b, tally)),
        bevel_bottom: optional(el.child("bevelB"), tally, |b| bevel_entry(b, tally)),
        extrusion_colour: optional(el.child("extrusionClr"), tally, |c| colour_in(c, tally)),
        contour_colour: optional(el.child("contourClr"), tally, |c| colour_in(c, tally)),
    })
}

// ---- the VSDX extensions -----------------------------------------------------------------------------------------------------

/// The `vt:lineStyle`s of `vt:lineStyles`' child `which` (`vt:fmtSchemeLineStyles` or `vt:fmtConnectorSchemeLineStyles`): each one's `vt:lineEx` and its
/// `vt:sketch` where it has one.
fn line_ex_list(styles: &El, which: &str, tally: &Tally) -> Vec<Option<LineEx>> {
    let Some(list) = styles.child(which) else { return Vec::new() };
    capped(list.children_named("lineStyle"), tally, |style| {
        let ex = style.child("lineEx")?;
        Some(LineEx {
            rounding_emu: opt_i64(ex, "rndg")?,
            start: opt_u32(ex, "start")?,
            start_size: opt_u32(ex, "startSize")?,
            end: opt_u32(ex, "end")?,
            end_size: opt_u32(ex, "endSize")?,
            pattern: opt_u32(ex, "pattern")?,
            sketch: style.child("sketch").map(|sketch| sketch_entry(sketch, tally)),
        })
    })
}

/// A `vt:sketch`. That it is there turns the sketch on, so an attribute that cannot be read is left out and counted, and takes neither the
/// sketch nor the line style with it.
fn sketch_entry(el: &El, tally: &Tally) -> SketchEntry {
    fn kept<T>(read: Option<Option<T>>, tally: &Tally) -> Option<T> {
        tally.unread_if(read.is_none());
        read.flatten()
    }
    SketchEntry {
        points: kept(opt_u32(el, "numPts"), tally),
        line_amp: kept(opt_plain(el, "lnAmp"), tally),
        fill_amp: kept(opt_plain(el, "fillAmp"), tally),
        line_weight_emu: kept(opt_plain(el, "lnWeight"), tally),
    }
}

/// The `vt:fontProps` of `vt:fontStylesGroup`'s child `which`.
fn font_list(group: &El, which: &str, tally: &Tally) -> Vec<Option<FontProps>> {
    let Some(list) = group.child(which) else { return Vec::new() };
    capped(list.children_named("fontProps"), tally, |props| {
        let colour = match props.child("color") {
            Some(c) => Some(colour_in(c, tally)?),
            None => None,
        };
        Some(FontProps { style: opt_u32(props, "style")?, colour })
    })
}

/// A `vt:variationClrScheme`: `monotone` (false where absent) and `vt:varColor1` to `vt:varColor7`, each an `a:srgbClr` or `a:sysClr` (a
/// colour that is not one of those is left unread, and the variant counts as read).
fn colour_variant(el: &El, tally: &Tally) -> Option<ColourVariant> {
    let monotone = match el.attr("monotone") {
        None => false,
        Some(t) => boolean(t)?,
    };
    let mut colours: [Option<Rgba>; 7] = [None; 7];
    for (i, slot) in colours.iter_mut().enumerate() {
        *slot = el.child(&format!("varColor{}", i + 1)).and_then(colour);
        tally.unread_if(slot.is_none());
    }
    Some(ColourVariant { monotone, colours })
}

/// A `vt:variationStyleScheme` and its `vt:varStyle`s.
fn style_variant(el: &El, tally: &Tally) -> Option<StyleVariant> {
    let embellishment = opt_u32(el, "embellishment")?;
    let styles = capped(el.children_named("varStyle"), tally, |s| {
        Some(VarStyle {
            fill_idx: opt_u32(s, "fillIdx")?,
            line_idx: opt_u32(s, "lineIdx")?,
            effect_idx: opt_u32(s, "effectIdx")?,
            font_idx: opt_u32(s, "fontIdx")?,
        })
    });
    // A `varStyle` that cannot be read keeps its place as a default one: an index into the variant still lands on the entry it names.
    Some(StyleVariant { embellishment, styles: styles.into_iter().map(Option::unwrap_or_default).collect() })
}
