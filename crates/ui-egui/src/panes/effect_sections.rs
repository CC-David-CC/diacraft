//! The sections of the Format Shape pane's Effects tab (`shape-effects.md`): Shadow, Reflection, Glow, Soft Edges, 3-D Format and 3-D Rotation, each under
//! a heading that opens and closes it. Shadow holds the controls of `format_fx.rs`; Reflection, Glow and Soft Edges hold those of `effect_fields.rs`; 3-D Format and 3-D
//! Rotation hold those of `effect_3d.rs`. **Which sections are open is the program's and not the drawing's**: a click on a heading and an
//! options item of the Effects menu change it, a new drawing keeps it, and a new start of the program begins with Shadow open. A heading is view state of the pane, like
//! the pane's tabs, so a click on it sends no command.

use egui::{CornerRadius, Rect, Response, Sense, Stroke, Ui, pos2, vec2};

use crate::app::DiacraftApp;
use crate::panes::effect_fields::Effect;
use crate::theme::{self, Tokens, size};
use crate::widgets;

/// A section of the Effects tab, top to bottom: the order of the Effects menu, with 3-D Format in Bevel's place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EffectSection {
    Shadow,
    Reflection,
    Glow,
    SoftEdges,
    Format3d,
    Rotation3d,
}

impl EffectSection {
    pub(crate) const ALL: [EffectSection; 6] = [
        EffectSection::Shadow,
        EffectSection::Reflection,
        EffectSection::Glow,
        EffectSection::SoftEdges,
        EffectSection::Format3d,
        EffectSection::Rotation3d,
    ];

    /// The name the heading shows and `format.options` takes.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            EffectSection::Shadow => "Shadow",
            EffectSection::Reflection => "Reflection",
            EffectSection::Glow => "Glow",
            EffectSection::SoftEdges => "Soft Edges",
            EffectSection::Format3d => "3-D Format",
            EffectSection::Rotation3d => "3-D Rotation",
        }
    }

    /// The section named `name`, in any case.
    pub(crate) fn from_name(name: &str) -> Option<EffectSection> {
        EffectSection::ALL.into_iter().find(|s| s.name().eq_ignore_ascii_case(name.trim()))
    }

    /// The names of the sections, as a refusal lists them.
    pub(crate) fn names() -> String {
        EffectSection::ALL.into_iter().map(EffectSection::name).collect::<Vec<_>>().join(", ")
    }

    /// Its place from the top, which names its elements (`pane.format.effects.{n}`).
    fn place(self) -> usize {
        self as usize
    }
}

/// Which sections are open, and the one to bring into view the next time the tab is drawn.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sections {
    open: [bool; EffectSection::ALL.len()],
    reveal: Option<EffectSection>,
}

impl Default for Sections {
    /// Shadow open and the rest closed, as the pane's page pictures it.
    fn default() -> Self {
        let mut open = [false; EffectSection::ALL.len()];
        open[EffectSection::Shadow.place()] = true;
        Sections { open, reveal: None }
    }
}

impl Sections {
    /// Opens `section` and brings it into view; the others stay as they are.
    pub(crate) fn expand(&mut self, section: EffectSection) {
        if let Some(open) = self.open.get_mut(section.place()) {
            *open = true;
        }
        self.reveal = Some(section);
    }

    fn toggle(&mut self, section: EffectSection) {
        if let Some(open) = self.open.get_mut(section.place()) {
            *open = !*open;
        }
    }

    fn is_open(&self, section: EffectSection) -> bool {
        self.open.get(section.place()).copied().unwrap_or(false)
    }
}

/// How tall a heading's row is, in points.
const HEADING_H: f32 = 22.0;

impl DiacraftApp {
    /// The Effects tab: its sections, each under its heading. `selected` says whether a shape is selected, so that the controls can act on it.
    pub(super) fn effects_tab(&mut self, ui: &mut Ui, t: &Tokens, selected: bool) {
        let reveal = self.ui.panes.format.effects.reveal.take();
        for section in EffectSection::ALL {
            let heading = self.effect_heading(ui, t, section);
            if heading.clicked() {
                self.ui.panes.format.effects.toggle(section);
            }
            let mut shown = heading.rect;
            if self.ui.panes.format.effects.is_open(section) {
                shown = shown.union(self.effect_body(ui, t, section, selected));
            }
            if reveal == Some(section) {
                // No alignment: the pane scrolls only as far as it must, and never past the heading.
                ui.scroll_to_rect(shown, None);
            }
            ui.add_space(4.0);
        }
    }

    /// A section's heading: a mark that points right while it is closed and down while it is open, and its name. A press opens or closes it.
    fn effect_heading(&mut self, ui: &mut Ui, t: &Tokens, section: EffectSection) -> Response {
        let open = self.ui.panes.format.effects.is_open(section);
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), HEADING_H), Sense::click());
        widgets::name_toggle(&resp, true, open, section.name());
        let painter = ui.painter();
        if resp.hovered() || resp.has_focus() {
            painter.rect_filled(rect, CornerRadius::same(2), t.hover);
        }
        let mark = pos2(rect.left() + 8.0, rect.center().y);
        if open {
            crate::icons::chevron(painter, mark, 3.0, t.text);
        } else {
            let ink = Stroke::new(1.2, t.text);
            painter.line_segment([mark + vec2(-1.5, -3.0), mark + vec2(1.5, 0.0)], ink);
            painter.line_segment([mark + vec2(1.5, 0.0), mark + vec2(-1.5, 3.0)], ink);
        }
        painter.text(pos2(rect.left() + 18.0, rect.center().y), egui::Align2::LEFT_CENTER, section.name(), theme::font(size::TAB), t.text);
        self.note(format!("pane.format.effects.{}", section.place()), rect, true);
        resp
    }

    /// What an open section holds. → where it was drawn.
    fn effect_body(&mut self, ui: &mut Ui, t: &Tokens, section: EffectSection, selected: bool) -> Rect {
        let body = ui.scope(|ui| match section {
            EffectSection::Shadow => self.shadow_section(ui, t, selected),
            EffectSection::Reflection => self.effect_section(ui, t, Effect::Reflection, selected),
            EffectSection::Glow => self.effect_section(ui, t, Effect::Glow, selected),
            EffectSection::SoftEdges => self.effect_section(ui, t, Effect::SoftEdges, selected),
            EffectSection::Format3d => self.format_3d_section(ui, t, selected),
            EffectSection::Rotation3d => self.rotation_3d_section(ui, t, selected),
        });
        self.note(format!("pane.format.effects.{}.body", section.place()), body.response.rect, true);
        body.response.rect
    }
}
