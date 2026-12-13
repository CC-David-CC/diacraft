//! The Reflection, Glow and Soft Edges sections of the Format Shape pane's Effects tab.
//! Each has **Presets** (so far its "No ..." tile alone: no tile ships until its values are measured), Glow has **Color**, and every number is a **field**
//! in the units of over a **spinner**: a button that takes one off, a slider over the range of the cell, and a button that adds one.
//!
//! **Every control works on a shape with no effect** (a field of an effect that is off writes its cell and nothing else), so the fields show what the cells hold,
//! whether or not the effect shows (`EffectFields`). With several shapes selected a field whose values differ is blank, no tile is marked and the spinner's buttons are quiet
//! (there is no value to step from); a value typed then writes all of them.
//!
//! **A typed number past its range is held to it** by the engine, which is the one place the ranges are applied; the field then shows what was written. A text that is no
//! number is refused in words. **A slider shows its value on the page as it is dragged and is one undo step**, and it sends nothing by only being shown:
//! its value is clamped and rounded to a whole number only when a person moves it.

use diacraft_engine::formatting::{EffectFields, GLOW_MAX_POINTS, REFLECTION_MAX_POINTS, Rgb, SOFT_EDGES_MAX_POINTS};
use diacraft_units::Unit;
use egui::{Ui, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::format::Mix;
use crate::measure::{number_text, parse_angle, parse_length};
use crate::panes::fields::{Field, LABEL_W, Target};
use crate::theme::{self, Tokens, size};

/// How much a press of a spinner's button adds or takes off, in the field's unit (**ours**: the specification gives no step for these fields).
const STEP: f64 = 1.0;

/// An effect with a section of its own here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Effect {
    Reflection,
    Glow,
    SoftEdges,
}

/// What a field's number is.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Measure {
    /// A share, shown as percent.
    Percent,
    /// A length on the paper in points.
    Points,
    /// An angle in degrees.
    Degrees,
}

impl Measure {
    pub(super) fn shown(self, value: f64) -> String {
        match self {
            Measure::Percent => format!("{}%", number_text(value)),
            Measure::Points => format!("{} pt", number_text(value)),
            Measure::Degrees => format!("{} deg", number_text(value)),
        }
    }

    /// The number a person typed, in the field's unit. Any finite number: the engine holds it to the range of the cell.
    pub(super) fn typed(self, text: &str, label: &str) -> Result<f64, String> {
        match self {
            Measure::Percent => text
                .trim()
                .trim_end_matches('%')
                .trim()
                .parse::<f64>()
                .ok()
                .filter(|n| n.is_finite())
                .ok_or_else(|| format!("{label} is a number of percent.")),
            Measure::Points => {
                let points = (Unit::Point.from_internal(parse_length(text, Unit::Point)?) * 1000.0).round() / 1000.0;
                if points.is_finite() { Ok(points) } else { Err(format!("{label} is a number of points.")) }
            }
            Measure::Degrees => {
                let degrees = parse_angle(text)?;
                if degrees.is_finite() { Ok(degrees) } else { Err(format!("{label} is a number of degrees.")) }
            }
        }
    }
}

/// A field of a section.
struct Row {
    label: &'static str,
    /// What a screen reader calls its slider, and after "Decrease the" and "Increase the" its buttons.
    spoken: &'static str,
    /// The pane's name of the field.
    name: &'static str,
    /// The key of the effect's command it writes.
    key: &'static str,
    measure: Measure,
    /// The most the cell takes, in the field's unit (the least is 0).
    most: f64,
    read: fn(&EffectFields) -> f64,
}

const REFLECTION_ROWS: [Row; 4] = [
    Row {
        label: "Transparency",
        spoken: "Reflection transparency",
        name: "pane.format.reflection.transparency",
        key: "transparency",
        measure: Measure::Percent,
        most: 100.0,
        read: |f| f.reflection.transparency,
    },
    Row {
        label: "Size",
        spoken: "Reflection size",
        name: "pane.format.reflection.size",
        key: "size",
        measure: Measure::Percent,
        most: 100.0,
        read: |f| f.reflection.size,
    },
    Row {
        label: "Blur",
        spoken: "Reflection blur",
        name: "pane.format.reflection.blur",
        key: "blur",
        measure: Measure::Points,
        most: REFLECTION_MAX_POINTS,
        read: |f| f.reflection.blur,
    },
    Row {
        label: "Distance",
        spoken: "Reflection distance",
        name: "pane.format.reflection.distance",
        key: "distance",
        measure: Measure::Points,
        most: REFLECTION_MAX_POINTS,
        read: |f| f.reflection.distance,
    },
];

const GLOW_ROWS: [Row; 2] = [
    Row {
        label: "Size",
        spoken: "Glow size",
        name: "pane.format.glow.size",
        key: "size",
        measure: Measure::Points,
        most: GLOW_MAX_POINTS,
        read: |f| f.glow.size,
    },
    Row {
        label: "Transparency",
        spoken: "Glow transparency",
        name: "pane.format.glow.transparency",
        key: "transparency",
        measure: Measure::Percent,
        most: 100.0,
        read: |f| f.glow.transparency,
    },
];

const SOFT_EDGES_ROWS: [Row; 1] = [Row {
    label: "Size",
    spoken: "Soft edges size",
    name: "pane.format.soft_edges.size",
    key: "size",
    measure: Measure::Points,
    most: SOFT_EDGES_MAX_POINTS,
    read: |f| f.soft_edges,
}];

impl Effect {
    const ALL: [Effect; 3] = [Effect::Reflection, Effect::Glow, Effect::SoftEdges];

    /// The window's command for the shapes selected.
    const fn command(self) -> &'static str {
        match self {
            Effect::Reflection => "format.reflection",
            Effect::Glow => "format.glow",
            Effect::SoftEdges => "format.softEdges",
        }
    }

    /// The engine's command, for a value typed for the shapes a field showed.
    const fn engine(self) -> &'static str {
        match self {
            Effect::Reflection => "shape.reflection",
            Effect::Glow => "shape.glow",
            Effect::SoftEdges => "shape.soft_edges",
        }
    }

    /// The name of the tile that takes the effect away, as the Presets button says it.
    const fn none_name(self) -> &'static str {
        match self {
            Effect::Reflection => "No Reflection",
            Effect::Glow => "No Glow",
            Effect::SoftEdges => "No Soft Edges",
        }
    }

    const fn presets_name(self) -> &'static str {
        match self {
            Effect::Reflection => "pane.format.reflection.presets",
            Effect::Glow => "pane.format.glow.presets",
            Effect::SoftEdges => "pane.format.soft_edges.presets",
        }
    }

    fn rows(self) -> &'static [Row] {
        match self {
            Effect::Reflection => &REFLECTION_ROWS,
            Effect::Glow => &GLOW_ROWS,
            Effect::SoftEdges => &SOFT_EDGES_ROWS,
        }
    }

    /// The size that says whether the effect shows: "No ..." writes it 0.
    fn size(self, f: &EffectFields) -> f64 {
        match self {
            Effect::Reflection => f.reflection.size,
            Effect::Glow => f.glow.size,
            Effect::SoftEdges => f.soft_edges,
        }
    }
}

/// What a value typed in an effect's field sends: the engine's command and its parameters, or why not. `None` for a name that is no such field.
pub(super) fn typed_effect(name: &str, text: &str) -> Option<Result<(&'static str, Value), String>> {
    Effect::ALL.into_iter().find_map(|effect| {
        let row = effect.rows().iter().find(|row| row.name == name)?;
        Some(row.measure.typed(text, row.label).map(|value| (effect.engine(), json!({ (row.key): value }))))
    })
}

impl DiacraftApp {
    /// What `of` gives of the effect fields of every shape selected, when it is the same.
    pub(super) fn effect_mix<T: PartialEq>(&self, of: impl Fn(&EffectFields) -> T) -> Mix<T> {
        self.format_view().map_or(Mix::Nothing, |v| v.mix(|l| of(&l.fx.effects.fields)))
    }

    /// The glow colour of the shapes selected, for the swatch and the Colors dialog.
    pub(crate) fn glow_colour_mix(&self) -> Mix<Rgb> {
        self.effect_mix(|f| f.glow.colour)
    }

    /// The controls of the section of `effect`. `selected` says whether a shape is selected.
    pub(super) fn effect_section(&mut self, ui: &mut Ui, t: &Tokens, effect: Effect, selected: bool) {
        self.effect_presets(ui, t, effect, selected);
        if effect == Effect::Glow {
            self.colour_swatch(ui, t, "Color", "pane.format.glow.colour", selected, ("FillColorGallery", "format.glow", "glow_colour", None));
        }
        for row in effect.rows() {
            self.effect_row(ui, t, effect, row, selected);
        }
    }

    /// The Presets button: "No ..." while no shape has the effect, **Custom** while they all have the same one, else blank.
    fn effect_presets(&mut self, ui: &mut Ui, t: &Tokens, effect: Effect, selected: bool) {
        let same = match effect {
            Effect::Reflection => matches!(self.effect_mix(|f| f.reflection), Mix::One(_)),
            Effect::Glow => matches!(self.effect_mix(|f| f.glow), Mix::One(_)),
            Effect::SoftEdges => matches!(self.effect_mix(|f| f.soft_edges), Mix::One(_)),
        };
        let shown = match self.effect_mix(|f| effect.size(f) <= 0.0) {
            Mix::One(true) => Some(effect.none_name().to_owned()),
            Mix::One(false) if same => Some("Custom".to_owned()),
            _ => None,
        };
        let items = [(effect.none_name().to_owned(), json!({"preset": "none"}))];
        self.choice_list(ui, t, "Presets", effect.presets_name(), shown, &items, effect.command(), selected);
    }

    /// A field of `effect` over its spinner.
    fn effect_row(&mut self, ui: &mut Ui, t: &Tokens, effect: Effect, row: &Row, selected: bool) {
        let one = match self.effect_mix(|f| (row.read)(f)) {
            Mix::One(value) => Some(value),
            _ => None,
        };
        let shapes = self.format_target();
        let target = shapes.as_ref().map(|(page, ids)| Target { page: *page, ids });
        let shown = one.map(|value| row.measure.shown(value));
        self.pane_field(ui, t, Field { label: row.label, name: row.name, shown, enabled: selected, why_not: Some("Nothing is selected"), target });
        ui.horizontal(|ui| {
            ui.add_space(LABEL_W + ui.spacing().item_spacing.x);
            self.spinner_button(ui, effect, row, ("down", "Decrease"), one, -STEP, selected);
            self.effect_slider(ui, t, effect, row, one, selected);
            self.spinner_button(ui, effect, row, ("up", "Increase"), one, STEP, selected);
        });
    }

    /// One of a spinner's two buttons: `delta` added to the value every shape has, held to the range. Quiet at the end of the range and while the shapes differ.
    #[allow(clippy::too_many_arguments)]
    fn spinner_button(&mut self, ui: &mut Ui, effect: Effect, row: &Row, words: (&str, &str), one: Option<f64>, delta: f64, selected: bool) {
        let (part, verb) = words;
        let next = one.map(|value| (((value + delta) * 1.0e4).round() / 1.0e4).clamp(0.0, row.most));
        let ok = selected && next.zip(one).is_some_and(|(next, now)| (next - now) * delta > 0.0);
        let label = if delta < 0.0 { "-" } else { "+" };
        let r = ui.add_enabled(ok, egui::Button::new(egui::RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(22.0, 20.0)));
        let name = format!("{verb} the {}", row.spoken.to_lowercase());
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ok, name.as_str()));
        self.note(format!("{}.{part}", row.name), r.rect, ok);
        if r.clicked()
            && ok
            && let Some(next) = next
        {
            self.pane_send(effect.command(), json!({ (row.key): next }));
        }
    }

    /// The slider of a field, over the range of its cell. While the shapes differ it stands at the start, and a drag writes them all.
    fn effect_slider(&mut self, ui: &mut Ui, t: &Tokens, effect: Effect, row: &Row, one: Option<f64>, selected: bool) {
        // Room for the second button after it.
        ui.spacing_mut().slider_width = (ui.available_width() - 36.0).clamp(50.0, 150.0);
        let mut value = one.unwrap_or(0.0);
        let resp = ui
            .scope(|ui| {
                Self::slider_colours(ui, t);
                // Clamped only when a person moves it: a value a file holds past the range, or between two whole numbers, is shown and not written.
                ui.add_enabled(
                    selected,
                    egui::Slider::new(&mut value, 0.0..=row.most).show_value(false).step_by(1.0).clamping(egui::SliderClamping::Edits),
                )
            })
            .inner;
        let name = format!("{}.slider", row.name);
        self.note(name.clone(), resp.rect, selected);
        resp.widget_info(|| egui::WidgetInfo::slider(selected, value, row.spoken));
        if selected {
            self.slider_send(&resp, &name, effect.command(), &json!({ (row.key): value }));
        }
    }
}
