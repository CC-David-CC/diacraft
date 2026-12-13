//! The 3-D Format and 3-D Rotation sections of the Format Shape pane's Effects tab.
//!
//! **3-D Format** has the Top and Bottom bevel galleries (No Bevel and the ten bevels whose numbers are known: Cutout and Round Convex wait, since which of the numbers 8
//! and 12 each is no source says), each with Width and Height; Depth and Contour with a colour and a size; the Material and Lighting galleries by their groups; the
//! lighting's Angle; and Reset. **3-D Rotation** has Presets (so far No Rotation alone: no tile ships until its values are measured), X, Y and Z with their nudge buttons,
//! Perspective with Narrow and Widen, Keep text flat, Distance from ground and Reset.
//!
//! **A bevel tile writes the type alone**: what width and height a bevel of the reference starts with is not measured, so none is made up.
//!
//! **Every control works on a shape with no effect** (a field of an effect that is off writes its cell and nothing else), so the fields show what the cells hold
//! (`EffectFields`). With several shapes selected a field whose values differ is blank, its buttons are quiet and no tile is marked; a value typed then writes all of them.
//! A typed number past its range is held to it by the engine, which is the one place the ranges are applied. A text that is no number is refused in words.
//!
//! **An angle's buttons go round the circle**: from 0, a step back is 350 degrees. A length's buttons stop at the ends of its range.

use diacraft_engine::formatting::{
    ANGLE_MAX_DEGREES, BEVEL_MAX_POINTS, EffectFields, GROUND_MAX_POINTS, PERSPECTIVE_MAX_DEGREES, Rgb, bevel_type, lighting_type, material_type,
};
use egui::{Align2, CornerRadius, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::format::Mix;
use crate::help::ScreenTips as _;
use crate::panes::effect_art::{self, Face};
use crate::panes::effect_fields::Measure;
use crate::panes::fields::{BoxLook, Field, LABEL_W, Target, label_column};
use crate::theme::{self, Tokens, size};
use crate::widgets::{self, label_colour};

/// Until the reference's step is read, an angle's button steps this far, in degrees.
const TURN: f64 = 10.0;
/// A length's button steps this far, in points.
const POINT: f64 = 1.0;
/// The width and the height of one of the two buttons of a number.
const BUTTON: [f32; 2] = [22.0, 20.0];
/// The least width a box and its label need.
const BOX_ROOM: f32 = LABEL_W + 74.0;
/// The side of a gallery's tile, and how many stand in a row.
const TILE: f32 = 40.0;
const PER_ROW: usize = 4;

/// Which of the two effects a control is for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Of {
    Bevel,
    Rotation,
}

impl Of {
    /// The window's command for the shapes selected.
    const fn command(self) -> &'static str {
        match self {
            Of::Bevel => "format.bevel",
            Of::Rotation => "format.rotation3d",
        }
    }

    /// The engine's command, for a value typed for the shapes a field showed.
    const fn engine(self) -> &'static str {
        match self {
            Of::Bevel => "shape.bevel",
            Of::Rotation => "shape.rotation_3d",
        }
    }

    const fn reset_name(self) -> &'static str {
        match self {
            Of::Bevel => "pane.format.bevel.reset",
            Of::Rotation => "pane.format.rotation.reset",
        }
    }
}

/// One of the two buttons of a number: its name among the pane's elements, its mark and what it adds.
#[derive(Clone, Copy)]
struct Nudge {
    part: &'static str,
    face: Face,
    delta: f64,
}

const fn nudge(part: &'static str, face: Face, delta: f64) -> Nudge {
    Nudge { part, face, delta }
}

/// The Less and More buttons of a spinner.
const fn less_more(step: f64) -> [Nudge; 2] {
    [nudge("down", Face::Less, -step), nudge("up", Face::More, step)]
}

/// A number of one of the two sections.
struct Num {
    label: &'static str,
    /// What the buttons' names say the number is, after Less and More.
    spoken: &'static str,
    /// The pane's name of the field.
    name: &'static str,
    of: Of,
    /// The key of the command it writes.
    key: &'static str,
    measure: Measure,
    least: f64,
    most: f64,
    /// An angle round a circle: its buttons go past the ends to the other one.
    wraps: bool,
    nudges: [Nudge; 2],
    read: fn(&EffectFields) -> f64,
}

/// A bevel's width or height.
const fn size_row(spoken: &'static str, label: &'static str, name: &'static str, key: &'static str, read: fn(&EffectFields) -> f64) -> Num {
    Num {
        label,
        spoken,
        name,
        of: Of::Bevel,
        key,
        measure: Measure::Points,
        least: 0.0,
        most: BEVEL_MAX_POINTS,
        wraps: false,
        nudges: less_more(POINT),
        read,
    }
}

static TOP_ROWS: [Num; 2] = [
    size_row("top bevel width", "Width", "pane.format.bevel.top.width", "top_width", |f| f.bevel.top_width),
    size_row("top bevel height", "Height", "pane.format.bevel.top.height", "top_height", |f| f.bevel.top_height),
];
static BOTTOM_ROWS: [Num; 2] = [
    size_row("bottom bevel width", "Width", "pane.format.bevel.bottom.width", "bottom_width", |f| f.bevel.bottom_width),
    size_row("bottom bevel height", "Height", "pane.format.bevel.bottom.height", "bottom_height", |f| f.bevel.bottom_height),
];
static DEPTH_SIZE: Num = size_row("depth size", "Size", "pane.format.bevel.depth.size", "depth_size", |f| f.bevel.depth_size);
static CONTOUR_SIZE: Num = size_row("contour size", "Size", "pane.format.bevel.contour.size", "contour_size", |f| f.bevel.contour_size);
static LIGHT_ANGLE: Num = Num {
    label: "Angle",
    spoken: "lighting angle",
    name: "pane.format.bevel.angle",
    of: Of::Bevel,
    key: "lighting_angle",
    measure: Measure::Degrees,
    least: 0.0,
    most: ANGLE_MAX_DEGREES,
    wraps: true,
    nudges: less_more(TURN),
    read: |f| f.bevel.lighting_angle,
};

/// An angle of the turn: its two buttons, the first adding.
const fn turn_row(label: &'static str, name: &'static str, key: &'static str, nudges: [Nudge; 2], read: fn(&EffectFields) -> f64) -> Num {
    Num {
        label,
        spoken: label,
        name,
        of: Of::Rotation,
        key,
        measure: Measure::Degrees,
        least: 0.0,
        most: ANGLE_MAX_DEGREES,
        wraps: true,
        nudges,
        read,
    }
}

static ROTATION_ROWS: [Num; 4] = [
    turn_row("X Rotation", "pane.format.rotation.x", "x", [nudge("left", Face::Left, TURN), nudge("right", Face::Right, -TURN)], |f| f.rotation_3d.x),
    turn_row("Y Rotation", "pane.format.rotation.y", "y", [nudge("up", Face::Up, TURN), nudge("down", Face::Down, -TURN)], |f| f.rotation_3d.y),
    turn_row(
        "Z Rotation",
        "pane.format.rotation.z",
        "z",
        [nudge("counterclockwise", Face::CounterClockwise, TURN), nudge("clockwise", Face::Clockwise, -TURN)],
        |f| f.rotation_3d.z,
    ),
    Num {
        label: "Perspective",
        spoken: "perspective",
        name: "pane.format.rotation.perspective",
        of: Of::Rotation,
        key: "perspective",
        measure: Measure::Degrees,
        least: 0.0,
        most: PERSPECTIVE_MAX_DEGREES,
        wraps: false,
        nudges: [nudge("narrow", Face::Narrow, -TURN), nudge("widen", Face::Widen, TURN)],
        read: |f| f.rotation_3d.perspective,
    },
];

static GROUND: Num = Num {
    label: "Distance from ground",
    spoken: "distance from ground",
    name: "pane.format.rotation.ground",
    of: Of::Rotation,
    key: "distance_from_ground",
    measure: Measure::Points,
    least: -GROUND_MAX_POINTS,
    most: GROUND_MAX_POINTS,
    wraps: false,
    nudges: less_more(POINT),
    read: |f| f.rotation_3d.distance_from_ground,
};

/// Every number of the two sections.
fn numbers() -> impl Iterator<Item = &'static Num> {
    TOP_ROWS.iter().chain(&BOTTOM_ROWS).chain([&DEPTH_SIZE, &CONTOUR_SIZE, &LIGHT_ANGLE]).chain(&ROTATION_ROWS).chain([&GROUND])
}

/// What a value typed in a field of these sections sends: the engine's command and its parameters, or why not. `None` for a name that is no such field.
pub(super) fn typed_3d(name: &str, text: &str) -> Option<Result<(&'static str, Value), String>> {
    let row = numbers().find(|row| row.name == name)?;
    Some(row.measure.typed(text, row.label).map(|value| (row.of.engine(), json!({ (row.key): value }))))
}

/// What a button writes: `delta` more than `value`, round the circle for an angle that wraps, else held to the range.
fn stepped(row: &Num, value: f64, delta: f64) -> f64 {
    let places = |n: f64| (n * 1.0e4).round() / 1.0e4;
    let next = places(value + delta);
    if row.wraps { places(next.rem_euclid(360.0)).min(row.most) } else { next.clamp(row.least, row.most) }
}

// ---- the galleries ---------------------------------------------------------------------------------------------------------------

/// What a gallery's tiles show.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Art {
    Bevel,
    Material,
    Light,
}

/// A gallery: its tiles by group, each `(the word the command takes, the name)`.
struct Gallery {
    art: Art,
    groups: &'static [(&'static str, &'static [(&'static str, &'static str)])],
    /// The number of a word.
    number: fn(&str) -> Option<u8>,
    /// What the button says for a 0 that no tile stands for.
    zero: &'static str,
}

/// No Bevel and the ten bevels whose numbers are known, in the order of their numbers.
const BEVELS: Gallery = Gallery {
    art: Art::Bevel,
    groups: &[(
        "",
        &[
            ("none", "No Bevel"),
            ("round", "Round"),
            ("relaxed_inset", "Relaxed Inset"),
            ("cross", "Cross"),
            ("slant", "Slant"),
            ("angle", "Angle"),
            ("soft_round", "Soft Round"),
            ("convex", "Convex"),
            ("divot", "Divot"),
            ("riblet", "Riblet"),
            ("hard_edge", "Hard Edge"),
        ],
    )],
    number: bevel_type,
    zero: "No Bevel",
};

const MATERIALS: Gallery = Gallery {
    art: Art::Material,
    groups: &[
        ("Standard", &[("matte", "Matte"), ("warm_matte", "Warm Matte"), ("plastic", "Plastic"), ("metal", "Metal")]),
        ("Special Effect", &[("dark_edge", "Dark Edge"), ("flat", "Flat"), ("soft_edge", "Soft Edge"), ("wireframe", "Wireframe")]),
        ("Translucent", &[("powder", "Powder"), ("translucent_powder", "Translucent Powder"), ("clear", "Clear")]),
    ],
    number: material_type,
    zero: "None",
};

const LIGHTS: Gallery = Gallery {
    art: Art::Light,
    groups: &[
        (
            "Neutral",
            &[
                ("three_point", "Three Point"),
                ("balance", "Balance"),
                ("soft", "Soft"),
                ("harsh", "Harsh"),
                ("flood", "Flood"),
                ("contrasting", "Contrasting"),
            ],
        ),
        ("Warm", &[("morning", "Morning"), ("sunrise", "Sunrise"), ("sunset", "Sunset")]),
        ("Cool", &[("chilly", "Chilly"), ("freezing", "Freezing")]),
        ("Special", &[("flat", "Flat"), ("two_point", "Two Point"), ("glow", "Glow"), ("bright_room", "Bright Room")]),
    ],
    number: lighting_type,
    zero: "None",
};

impl Gallery {
    /// What the button says of the number `n`: the tile's name, the word for none, or **Custom** for a number with no tile.
    fn name_of(&self, n: u8) -> &'static str {
        let tile = self.groups.iter().flat_map(|(_, tiles)| tiles.iter()).find(|(word, _)| (self.number)(word) == Some(n));
        match tile {
            Some((_, name)) => name,
            None if n == 0 => self.zero,
            None => "Custom",
        }
    }
}

/// A small caption over the rows of a part of a section.
fn caption(ui: &mut Ui, t: &Tokens, words: &str, enabled: bool) {
    ui.add_space(2.0);
    ui.label(egui::RichText::new(words).font(theme::font(size::LABEL)).color(label_colour(t, enabled)).strong());
}

impl DiacraftApp {
    /// The colour of the sides of the shapes selected, for the swatch and the Colors dialog.
    pub(crate) fn depth_colour_mix(&self) -> Mix<Rgb> {
        self.effect_mix(|f| f.bevel.depth_colour)
    }

    /// The colour of the contour of the shapes selected.
    pub(crate) fn contour_colour_mix(&self) -> Mix<Rgb> {
        self.effect_mix(|f| f.bevel.contour_colour)
    }

    /// The controls of the 3-D Format section. `selected` says whether a shape is selected.
    pub(super) fn format_3d_section(&mut self, ui: &mut Ui, t: &Tokens, selected: bool) {
        let top = self.effect_mix(|f| f.bevel.top_type);
        self.gallery(ui, t, ("Top bevel", "pane.format.bevel.top.presets", "top"), &BEVELS, top, selected);
        for row in &TOP_ROWS {
            self.number_row(ui, t, row, selected);
        }
        let bottom = self.effect_mix(|f| f.bevel.bottom_type);
        self.gallery(ui, t, ("Bottom bevel", "pane.format.bevel.bottom.presets", "bottom"), &BEVELS, bottom, selected);
        for row in &BOTTOM_ROWS {
            self.number_row(ui, t, row, selected);
        }
        caption(ui, t, "Depth", selected);
        self.colour_swatch(ui, t, "Color", "pane.format.bevel.depth.colour", selected, ("FillColorGallery", "format.bevel", "depth_colour", None));
        self.number_row(ui, t, &DEPTH_SIZE, selected);
        caption(ui, t, "Contour", selected);
        self.colour_swatch(
            ui,
            t,
            "Color",
            "pane.format.bevel.contour.colour",
            selected,
            ("FillColorGallery", "format.bevel", "contour_colour", None),
        );
        self.number_row(ui, t, &CONTOUR_SIZE, selected);
        ui.add_space(4.0);
        let material = self.effect_mix(|f| f.bevel.material);
        self.gallery(ui, t, ("Material", "pane.format.bevel.material", "material"), &MATERIALS, material, selected);
        let lighting = self.effect_mix(|f| f.bevel.lighting);
        self.gallery(ui, t, ("Lighting", "pane.format.bevel.lighting", "lighting"), &LIGHTS, lighting, selected);
        self.number_row(ui, t, &LIGHT_ANGLE, selected);
        self.reset_button(ui, t, Of::Bevel, selected);
    }

    /// The controls of the 3-D Rotation section.
    pub(super) fn rotation_3d_section(&mut self, ui: &mut Ui, t: &Tokens, selected: bool) {
        // No Rotation while no shape has a turn, Custom while they all have the same one, else blank.
        let shown = match self.effect_mix(|f| f.rotation_3d.rotation_type == 0) {
            Mix::One(true) => Some("No Rotation".to_owned()),
            Mix::One(false) if matches!(self.effect_mix(|f| f.rotation_3d), Mix::One(_)) => Some("Custom".to_owned()),
            _ => None,
        };
        let items = [("No Rotation".to_owned(), json!({"preset": "none"}))];
        self.choice_list(ui, t, "Presets", "pane.format.rotation.presets", shown, &items, Of::Rotation.command(), selected);
        for row in &ROTATION_ROWS {
            self.number_row(ui, t, row, selected);
        }
        self.keep_text_flat(ui, t, selected);
        ui.label(egui::RichText::new(GROUND.label).font(theme::font(size::LABEL)).color(label_colour(t, selected)));
        self.number_row(ui, t, &GROUND, selected);
        self.reset_button(ui, t, Of::Rotation, selected);
    }

    /// A number box with its two buttons beside it, or under it in a pane too narrow for both. The distance from the ground has its label on the line above, which is
    /// too long for the label column: its box starts where the others do.
    fn number_row(&mut self, ui: &mut Ui, t: &Tokens, row: &Num, selected: bool) {
        let one = match self.effect_mix(|f| (row.read)(f)) {
            Mix::One(value) if value.is_finite() => Some(value),
            _ => None,
        };
        let shapes = self.format_target();
        let shown = one.map(|value| row.measure.shown(value));
        let stacked = row.name == GROUND.name;
        let gap = ui.spacing().item_spacing.x;
        let buttons = BUTTON[0] * 2.0 + gap;
        let beside = ui.available_width() >= BOX_ROOM + buttons + gap * 2.0;
        let draw_box = |app: &mut DiacraftApp, ui: &mut Ui| {
            let target = shapes.as_ref().map(|(page, ids)| Target { page: *page, ids });
            let field =
                Field { label: row.label, name: row.name, shown: shown.clone(), enabled: selected, why_not: Some("Nothing is selected"), target };
            if stacked {
                ui.horizontal_top(|ui| {
                    ui.add_space(LABEL_W + gap);
                    ui.vertical(|ui| {
                        ui.set_max_width((ui.available_width() - 6.0).clamp(60.0, 170.0));
                        app.pane_box(ui, t, field, None, BoxLook { stacked: true, ..BoxLook::LINE });
                    });
                });
            } else {
                app.pane_field(ui, t, field);
            }
        };
        if beside {
            ui.horizontal_top(|ui| {
                let width = (ui.available_width() - buttons - gap).max(BOX_ROOM);
                ui.vertical(|ui| {
                    ui.set_width(width);
                    draw_box(self, ui);
                });
                self.nudge_buttons(ui, t, row, one, selected);
            });
        } else {
            draw_box(self, ui);
            ui.horizontal(|ui| {
                ui.add_space(LABEL_W + gap);
                self.nudge_buttons(ui, t, row, one, selected);
            });
        }
    }

    /// The two buttons of a number. Quiet while the shapes differ, and, for a length, at the end of its range.
    fn nudge_buttons(&mut self, ui: &mut Ui, t: &Tokens, row: &Num, one: Option<f64>, selected: bool) {
        for button in row.nudges {
            let next = one.map(|value| stepped(row, value, button.delta));
            let ok = selected && next.zip(one).is_some_and(|(next, now)| row.wraps || (next - now) * button.delta > 0.0);
            let (words, mark) = match button.face {
                Face::Less => (format!("Less ({})", row.spoken), "-"),
                Face::More => (format!("More ({})", row.spoken), "+"),
                Face::Left => ("Left".to_owned(), ""),
                Face::Right => ("Right".to_owned(), ""),
                Face::Up => ("Up".to_owned(), ""),
                Face::Down => ("Down".to_owned(), ""),
                Face::CounterClockwise => ("Counter-clockwise".to_owned(), ""),
                Face::Clockwise => ("Clockwise".to_owned(), ""),
                Face::Narrow => ("Narrow field of view".to_owned(), ""),
                Face::Widen => ("Widen field of view".to_owned(), ""),
            };
            let r =
                ui.add_enabled(ok, egui::Button::new(egui::RichText::new(mark).font(theme::font(size::LABEL))).min_size(vec2(BUTTON[0], BUTTON[1])));
            effect_art::nudge(ui.painter(), r.rect, button.face, label_colour(t, ok));
            r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ok, words.as_str()));
            self.note(format!("{}.{}", row.name, button.part), r.rect, ok);
            let r = r.screen_tip(words.as_str());
            if r.clicked()
                && ok
                && let Some(next) = next
            {
                self.pane_send(row.of.command(), json!({ (row.key): next }));
            }
        }
    }

    /// **Keep text flat**: ticked or not while the shapes agree, neither while they differ, when a press ticks them all.
    fn keep_text_flat(&mut self, ui: &mut Ui, t: &Tokens, selected: bool) {
        let mix = self.effect_mix(|f| f.rotation_3d.keep_text_flat);
        let on = matches!(mix, Mix::One(true));
        let differ = matches!(mix, Mix::Mixed);
        let words = egui::RichText::new("Keep text flat").font(theme::font(size::LABEL)).color(label_colour(t, selected));
        let r = ui.add_enabled(selected, egui::Checkbox::new(&mut { on }, words).indeterminate(differ));
        widgets::name_check(&r, selected, on, "Keep text flat");
        self.note("pane.format.rotation.keep_text_flat".to_owned(), r.rect, selected);
        if r.clicked() && selected {
            self.pane_send(Of::Rotation.command(), json!({"keep_text_flat": differ || !on}));
        }
    }

    /// **Reset** at the foot of a section, one undo step.
    fn reset_button(&mut self, ui: &mut Ui, t: &Tokens, of: Of, selected: bool) {
        ui.add_space(2.0);
        let words = egui::RichText::new("Reset").font(theme::font(size::LABEL)).color(label_colour(t, selected));
        let r = ui.add_enabled(selected, egui::Button::new(words));
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, selected, "Reset"));
        self.note(of.reset_name().to_owned(), r.rect, selected);
        if r.clicked() && selected {
            self.pane_send(of.command(), json!({"reset": true}));
        }
    }

    /// A labelled box that says which tile the shapes have, and opens the gallery's tiles by group. A press on a tile sends its word as `key` of `format.bevel`.
    fn gallery(&mut self, ui: &mut Ui, t: &Tokens, at: (&str, &str, &'static str), gallery: &Gallery, now: Mix<u8>, selected: bool) {
        let (label, name, key) = at;
        let now = match now {
            Mix::One(n) => Some(n),
            _ => None,
        };
        let shown = now.map(|n| gallery.name_of(n));
        self.note_shown(name, shown.unwrap_or(""));
        ui.horizontal(|ui| {
            label_column(ui, t, label, selected);
            let width = (ui.available_width() - 6.0).clamp(60.0, 170.0);
            let (rect, resp) = ui.allocate_exact_size(vec2(width, 22.0), if selected { Sense::click() } else { Sense::hover() });
            widgets::name_button(&resp, selected, label);
            ui.painter().rect(rect, CornerRadius::same(3), t.input_fill, Stroke::new(1.0, t.input_border), StrokeKind::Inside);
            let clip = ui.painter().with_clip_rect(Rect::from_min_max(rect.min, pos2(rect.right() - 16.0, rect.max.y)));
            clip.text(
                pos2(rect.left() + 6.0, rect.center().y),
                Align2::LEFT_CENTER,
                shown.unwrap_or(""),
                theme::font(size::LABEL),
                label_colour(t, selected),
            );
            crate::icons::chevron(ui.painter(), pos2(rect.right() - 8.0, rect.center().y), 2.5, label_colour(t, selected));
            self.note(name.to_owned(), rect, selected);
            if selected {
                egui::Popup::menu(&resp).close_behavior(egui::PopupCloseBehavior::CloseOnClick).show(|ui| {
                    let wide = TILE * PER_ROW as f32 + 4.0 * (PER_ROW as f32 - 1.0);
                    ui.set_width(wide + 8.0);
                    egui::ScrollArea::vertical().max_height(420.0).auto_shrink([true, true]).show(ui, |ui| {
                        for (heading, tiles) in gallery.groups {
                            if !heading.is_empty() {
                                ui.label(egui::RichText::new(*heading).font(theme::font(size::LABEL)).color(t.text_dim));
                            }
                            for row in tiles.chunks(PER_ROW) {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 4.0;
                                    for &(word, tile) in row {
                                        let marked = now.is_some() && now == (gallery.number)(word);
                                        if self.gallery_tile(ui, t, (name, word, tile), gallery.art, marked) {
                                            self.pane_send(Of::Bevel.command(), json!({ (key): word }));
                                        }
                                    }
                                });
                            }
                        }
                    });
                });
            }
        });
    }

    /// One tile of a gallery: its picture, its name for the pointer and a screen reader, and a frame in the accent when the shapes have it. → whether it was pressed.
    fn gallery_tile(&mut self, ui: &mut Ui, t: &Tokens, at: (&str, &str, &str), art: Art, marked: bool) -> bool {
        let (gallery, word, name) = at;
        let (rect, resp) = ui.allocate_exact_size(vec2(TILE, TILE), Sense::click());
        widgets::name_toggle(&resp, true, marked, name);
        let painter = ui.painter();
        let ground = if resp.hovered() || resp.has_focus() { t.hover } else { t.tile_fill };
        painter.rect_filled(rect, CornerRadius::same(2), ground);
        match art {
            Art::Bevel => effect_art::bevel(painter, rect, word, t),
            Art::Material => effect_art::material(painter, rect, word, t),
            Art::Light => effect_art::light(painter, rect, word),
        }
        let frame = if marked { Stroke::new(2.0, t.accent) } else { Stroke::new(1.0, t.tile_border) };
        painter.rect_stroke(rect, CornerRadius::same(2), frame, StrokeKind::Inside);
        self.note(format!("{gallery}.{word}"), rect, true);
        resp.screen_tip(name).clicked()
    }
}
