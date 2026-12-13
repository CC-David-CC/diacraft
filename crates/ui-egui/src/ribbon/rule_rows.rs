//! The rows of Process, Diagram Validation, **Rules to Check** and **Import Rules From**.
//!
//! **Rules to Check** lists the drawing's rule sets that are not hidden (`process.rule_sets`), each with a tick while it is checked; a row turns the set on or off (`process.rule_set_enable`, one undo
//! step). A set with a rule DiaCraft cannot run says so after its name: it is kept and listed, and the check leaves its issues as they are. **Import Rules From** lists the two sets DiaCraft ships;
//! a row imports one (`process.import_rules {from}`), which replaces the set the drawing holds under the same universal name. DiaCraft keeps one drawing open in a window, so the other open drawings
//! the reference lists have no rows here: `process.import_rules {from: <path>}` imports the sets of a file.

use egui::{Align2, Sense, Stroke, Ui, pos2, vec2};
use serde_json::{Value, json};

use super::controls::{self, Cx};
use crate::app::DiacraftApp;
use crate::theme::{self, size};
use crate::widgets::{self, label_colour, paint_button_bg};

/// The width of both sub-menus: room for "DiaCraft Rule Set" and "(some rules are not run)".
pub(crate) const WIDTH: f32 = 260.0;

/// The most rows a list of rule sets draws: a file holds at most 1,000 sets.
const MAX_ROWS: usize = 200;

/// A rule set the menu lists.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SetRow {
    pub id: u32,
    pub name: String,
    pub enabled: bool,
    /// Whether the set holds a rule DiaCraft does not run.
    pub partial: bool,
}

/// The rule sets of the drawing that its menu lists, in the file's order: those that are not hidden.
pub(crate) fn read(app: &mut DiacraftApp) -> Vec<SetRow> {
    let Ok(answer) = app.session.execute("process.rule_sets", &json!({})) else { return Vec::new() };
    answer.get("rule_sets").and_then(Value::as_array).map(|list| rows_of(list)).unwrap_or_default()
}

/// The rows of the sets `process.rule_sets` answered.
pub(crate) fn rows_of(list: &[Value]) -> Vec<SetRow> {
    list.iter()
        .take(MAX_ROWS)
        .filter(|set| set.get("hidden").and_then(Value::as_bool) != Some(true))
        .filter_map(|set| {
            let id = set.get("id").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok())?;
            let name = set.get("name").and_then(Value::as_str).filter(|n| !n.is_empty()).or_else(|| set.get("name_u").and_then(Value::as_str))?;
            let partial = set
                .get("rules")
                .and_then(Value::as_array)
                .is_some_and(|rules| rules.iter().any(|r| r.get("runs").and_then(Value::as_bool) == Some(false)));
            Some(SetRow { id, name: name.to_owned(), enabled: set.get("enabled").and_then(Value::as_bool).unwrap_or(false), partial })
        })
        .collect()
}

/// One row of a list, with a tick before its label where `ticked` says so: whether it was clicked.
fn row(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, label: &str, ticked: Option<bool>, name: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width().max(WIDTH - 12.0), 24.0), Sense::click());
    widgets::name_button(&resp, true, label);
    paint_button_bg(ui, rect, &resp, true, false, &cx.t, 3);
    if ticked == Some(true) {
        let b = egui::Rect::from_center_size(pos2(rect.left() + 14.0, rect.center().y), vec2(10.0, 10.0));
        let (a, m, z) = (b.left_top() + vec2(0.5, 5.0), b.left_top() + vec2(3.5, 8.0), b.left_top() + vec2(9.5, 1.5));
        ui.painter().line_segment([a, m], Stroke::new(1.6, cx.t.text));
        ui.painter().line_segment([m, z], Stroke::new(1.6, cx.t.text));
    }
    ui.painter().text(pos2(rect.left() + 30.0, rect.center().y), Align2::LEFT_CENTER, label, theme::font(size::LABEL), label_colour(&cx.t, true));
    app.note(name.to_owned(), rect, true);
    resp.clicked()
}

/// The rows of Rules to Check: each rule set, ticked while it is checked.
pub(crate) fn sets(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx) {
    let rows = read(app);
    if rows.is_empty() {
        ui.add_space(2.0);
        ui.label(egui::RichText::new("The drawing holds no rule set.").font(theme::font(size::LABEL)).color(cx.t.text_dim));
        ui.add_space(2.0);
        return;
    }
    for set in rows {
        let label = if set.partial { format!("{} (some rules are not run)", set.name) } else { set.name.clone() };
        if row(app, ui, cx, &label, Some(set.enabled), &format!("menu.RulesToCheck.{}", set.id)) {
            if let Err(e) = app.execute("process.rule_set_enable", &json!({"rule_set": set.id, "enabled": !set.enabled})) {
                app.set_notice(&e.to_string());
            }
            controls::chosen(app, ui);
        }
    }
}

/// The two sets DiaCraft ships: the caption of a row and the `from` it imports.
pub(crate) const SOURCES: [(&str, &str); 2] = [("Flowchart Rule Set", "flowchart"), ("DiaCraft Rule Set", "diacraft")];

/// The rows of Import Rules From.
pub(crate) fn sources(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx) {
    for (label, from) in SOURCES {
        if row(app, ui, cx, label, None, &format!("menu.RulesImportFrom.{from}")) {
            if let Err(e) = app.execute("process.import_rules", &json!({"from": from})) {
                app.set_notice(&e.to_string());
            }
            controls::chosen(app, ui);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rows_are_the_sets_that_are_not_hidden_and_a_set_with_a_rule_that_is_not_run_says_so() {
        let list = vec![
            json!({"id": 1, "name": "Flowchart Rule Set", "name_u": "Flowchart", "enabled": true, "hidden": false, "rules": [{"runs": true}, {"runs": true}]}),
            json!({"id": 2, "name": "", "name_u": "BPMN", "enabled": false, "hidden": null, "rules": [{"runs": true}, {"runs": false}]}),
            json!({"id": 3, "name": "Secret", "enabled": true, "hidden": true, "rules": []}),
            json!({"name": "no id"}),
        ];
        let rows = rows_of(&list);
        assert_eq!(
            rows,
            vec![
                SetRow { id: 1, name: "Flowchart Rule Set".to_owned(), enabled: true, partial: false },
                SetRow { id: 2, name: "BPMN".to_owned(), enabled: false, partial: true },
            ]
        );
    }
}
