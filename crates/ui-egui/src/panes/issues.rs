//! The Issues pane: what Process, Diagram Validation, **Check Diagram** shows when
//! the check found something, and what **Issues Window** shows and hides. It lists the issues `process.issues` answers in a table with the columns **Rule** and **Category** and, while the ignored
//! issues are shown, **Ignored**; a row of an ignored issue is shaded and its words are dimmer. A status line says when the drawing was last checked and how many issues are listed and ignored.
//!
//! **What it does.** A click on a row goes to the issue's page and selects its shape (`window.showIssue`); the row selected shows its one fix button, **Delete Connector** or **Select Both**
//! Under the table. The right-click menu has the ignore choices, Show Ignored Issues and Arrange By (the rules' order, rule, category or page). **The pane never checks by itself**: it
//! reads the issues the drawing holds, again after each edit (once for each revision, never for each frame), and the next check is the person's (Check Diagram, or the button at the top of the pane).
//! An issue whose shape or page the drawing no longer has stays on the list, dimmed, with the words the engine gives (`shape not found`), until the next check.
//!
//! **What it does not do.** It changes no shape: a fix runs the engine's command the issue names, as one undo step. It lists at most [`MAX_ROWS`] rows (the command lists them all).

use std::sync::Arc;

use egui::{Align2, CornerRadius, RichText, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::comments_ui::text_button;
use crate::panes::Pane;
use crate::theme::{self, Tokens, size};
use crate::widgets::{self, label_colour, paint_button_bg};

/// The most rows of the table the pane draws: a check holds up to 10,000 issues, and a frame draws a list.
const MAX_ROWS: usize = 300;

/// How the rows are arranged: the engine's order (the rules in order and each rule's issues in order), or by one column.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Arrange {
    #[default]
    Rules,
    Rule,
    Category,
    Page,
}

impl Arrange {
    /// The words of the menu's row.
    fn words(self) -> &'static str {
        match self {
            Arrange::Rules => "Arrange by Order of Rules",
            Arrange::Rule => "Arrange by Rule",
            Arrange::Category => "Arrange by Category",
            Arrange::Page => "Arrange by Page",
        }
    }

    /// The word the window state says.
    const fn word(self) -> &'static str {
        match self {
            Arrange::Rules => "rules",
            Arrange::Rule => "rule",
            Arrange::Category => "category",
            Arrange::Page => "page",
        }
    }
}

/// The one fix an issue offers (`process.issues`' `fix`).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FixView {
    pub action: String,
    pub command: String,
    pub params: Value,
}

impl FixView {
    /// The button's words.
    fn words(&self) -> &'static str {
        match self.action.as_str() {
            "delete_connector" => "Delete Connector",
            "select_both" => "Select Both",
            _ => "Fix",
        }
    }
}

/// One issue as the pane keeps it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct IssueView {
    pub id: u32,
    pub rule: String,
    pub category: String,
    pub page: Option<u32>,
    pub shape: Option<u32>,
    pub ignored: bool,
    /// `issue` or `rule` where the issue is ignored, else empty.
    pub ignored_by: String,
    /// What the engine says is wrong with the issue's place (`shape not found`), else empty.
    pub note: String,
    pub fix: Option<FixView>,
}

/// What `process.issues` answered, for the revision of the drawing it was asked of.
#[derive(Clone, Debug, Default)]
pub(crate) struct Listed {
    generation: u64,
    revision: u64,
    pub issues: Vec<IssueView>,
    /// How many issues are ignored, listed or not.
    pub ignored: usize,
    pub show_ignored: bool,
    pub last_validated: Option<String>,
    /// The engine's words when it would not answer.
    pub error: Option<String>,
}

/// What the pane keeps between frames.
#[derive(Default)]
pub struct IssuesState {
    listed: Option<Arc<Listed>>,
    /// The issue selected, by its `ID`.
    selected: Option<u32>,
    arrange: Arrange,
    /// The pane was drawn in this frame (for the window state).
    shown: bool,
    /// How many times a check has been run from the window: the window state and the tests count them.
    checks: u64,
    /// The box that says "No issues were found." is on the screen.
    box_open: bool,
    /// An issue was just selected: the pane scrolls to its fix.
    reveal: bool,
}

impl IssuesState {
    /// A new frame: the pane has not been drawn in it yet.
    pub(crate) fn next_frame(&mut self) {
        self.shown = false;
    }

    /// Whether the box that says no issue was found is open.
    pub(crate) fn box_open(&self) -> bool {
        self.box_open
    }
}

fn whole(v: &Value) -> Option<u32> {
    v.as_u64().and_then(|n| u32::try_from(n).ok())
}

fn text(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or("").to_owned()
}

/// What `process.issues` answered, as the pane keeps it. A row with no `id` is left out.
pub(crate) fn listed_of(answer: &Value, generation: u64, revision: u64) -> Listed {
    let issues = answer
        .get("issues")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(|i| {
                    let id = i.get("id").and_then(whole)?;
                    let fix = i.get("fix").filter(|f| f.is_object()).map(|f| FixView {
                        action: text(f, "action"),
                        command: text(f, "command"),
                        params: f.get("params").cloned().unwrap_or(Value::Null),
                    });
                    Some(IssueView {
                        id,
                        rule: text(i, "description"),
                        category: text(i, "category"),
                        page: i.get("page").and_then(whole),
                        shape: i.get("shape").and_then(whole),
                        ignored: i.get("ignored").and_then(Value::as_bool).unwrap_or(false),
                        ignored_by: text(i, "ignored_by"),
                        note: text(i, "note"),
                        fix,
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    Listed {
        generation,
        revision,
        issues,
        ignored: answer.get("ignored").and_then(Value::as_u64).and_then(|n| usize::try_from(n).ok()).unwrap_or(0),
        show_ignored: answer.get("show_ignored").and_then(Value::as_bool).unwrap_or(false),
        last_validated: answer.get("last_validated").and_then(Value::as_str).map(str::to_owned),
        error: None,
    }
}

/// "1 issue", "5 issues".
fn counted(n: usize) -> String {
    if n == 1 { "1 issue".to_owned() } else { format!("{n} issues") }
}

/// The status line: when the drawing was last checked, and how many issues are listed and ignored.
pub(crate) fn status_line(listed: &Listed) -> String {
    let shown = listed.issues.iter().filter(|i| !i.ignored).count();
    let tail = if listed.ignored == 0 { counted(shown) } else { format!("{}, {} ignored", counted(shown), listed.ignored) };
    match &listed.last_validated {
        Some(when) => format!("Last checked {}: {tail}", diacraft_engine::shown(when, 40)),
        None => format!("Not checked yet: {tail}"),
    }
}

/// The rows in the order `how` says.
fn arranged(issues: &[IssueView], how: Arrange) -> Vec<&IssueView> {
    let mut rows: Vec<&IssueView> = issues.iter().collect();
    match how {
        Arrange::Rules => {}
        Arrange::Rule => rows.sort_by(|a, b| a.rule.cmp(&b.rule)),
        Arrange::Category => rows.sort_by(|a, b| a.category.cmp(&b.category)),
        Arrange::Page => rows.sort_by_key(|i| i.page.unwrap_or(u32::MAX)),
    }
    rows
}

impl DiacraftApp {
    /// The issues the drawing holds as they stand for the revision of the drawing now: read again when the revision is not the last one's.
    fn issues_listed(&mut self) -> Option<Arc<Listed>> {
        self.session.document()?;
        let (generation, revision) = (self.ui.generation, self.session.revision());
        if let Some(listed) = self.ui.panes.issues.listed.as_ref().filter(|l| (l.generation, l.revision) == (generation, revision)) {
            return Some(Arc::clone(listed));
        }
        let listed = match self.session.execute("process.issues", &json!({})) {
            Ok(answer) => listed_of(&answer, generation, revision),
            Err(e) => Listed { generation, revision, error: Some(crate::panes::alt_text::alt_words(&e)), ..Listed::default() },
        };
        let listed = Arc::new(listed);
        // The issue selected stays selected while the drawing still lists it.
        if let Some(id) = self.ui.panes.issues.selected
            && !listed.issues.iter().any(|i| i.id == id)
        {
            self.ui.panes.issues.selected = None;
        }
        self.ui.panes.issues.listed = Some(Arc::clone(&listed));
        Some(listed)
    }

    /// Forgets what the pane holds: another drawing replaced the open one.
    pub(super) fn forget_issues_pane(&mut self) {
        self.ui.panes.issues = IssuesState::default();
    }

    /// `window.checkDiagram`: runs `process.check_diagram`. A check that found something opens the Issues pane; one that found nothing opens the box that says so and leaves the pane as it is.
    pub(crate) fn check_diagram_command(&mut self) -> diacraft_engine::Result<()> {
        let answer = self.execute("process.check_diagram", &json!({}))?;
        self.ui.panes.issues.checks += 1;
        let found = answer.get("issues").and_then(Value::as_u64).unwrap_or(0);
        if found == 0 {
            self.ui.panes.issues.box_open = true;
        } else {
            self.ui.panes.open(Pane::Issues);
        }
        Ok(())
    }

    /// `window.showIssue`: goes to the issue's page and selects its shape (an issue of a page selects none), marks the issue in the pane and opens the pane. An issue the drawing does not list
    /// is refused in words.
    pub(crate) fn show_issue_command(&mut self, issue: u32) -> diacraft_engine::Result<()> {
        const ID: &str = "window.showIssue";
        let bad = |msg: String| diacraft_engine::EngineError::BadParams { cmd: ID.to_owned(), msg };
        let listed = self.issues_listed().ok_or_else(|| bad("no document open".to_owned()))?;
        let Some(found) = listed.issues.iter().find(|i| i.id == issue) else {
            return Err(bad(format!("no issue has id {issue}")));
        };
        if let Some(page) = found.page
            && found.note.is_empty()
            && self.current_page() != Some(page)
        {
            self.execute("page.select", &json!({"id": page}))?;
        }
        match (found.shape, found.note.is_empty()) {
            (Some(shape), true) => self.select(&[shape]),
            _ => self.select(&[]),
        }
        self.ui.panes.issues.selected = Some(issue);
        self.ui.panes.issues.reveal = true;
        self.ui.panes.open(Pane::Issues);
        Ok(())
    }

    /// What the drawing says of the issue selected in the pane: whether it is ignored on its own and whether its rule is. `None` when none is selected or the drawing no longer holds it.
    fn selected_state(&self) -> Option<(bool, bool)> {
        let id = self.ui.panes.issues.selected?;
        let v = &self.session.document()?.validation;
        let issue = v.issues.iter().find(|i| i.id == id)?;
        Some((issue.ignored, v.rule(issue.rule_set, issue.rule).is_some_and(|r| r.ignored)))
    }

    /// Whether `window.ignoreIssue` with the params `args` (a JSON object `{rule, on}`, as the ribbon holds them; none: any choice) has something to do: an issue is selected, and it is not
    /// already in the state the choice leads to. The words of the refusal when it has not.
    pub(crate) fn ignore_issue_verdict(&self, args: &str) -> std::result::Result<(), String> {
        let (ignored, rule_ignored) = self.selected_state().ok_or_else(|| "no issue is selected in the Issues pane".to_owned())?;
        let params: Value = serde_json::from_str(args).unwrap_or(Value::Null);
        let (rule, on) = (params.get("rule").and_then(Value::as_bool), params.get("on").and_then(Value::as_bool));
        match (rule, on) {
            (Some(false), Some(true)) if ignored => Err("the issue is ignored already".to_owned()),
            (Some(false), Some(false)) if !ignored => Err("the issue is not ignored on its own".to_owned()),
            (Some(true), Some(true)) if rule_ignored => Err("the rule is ignored already".to_owned()),
            (Some(true), Some(false)) if !rule_ignored => Err("the rule is not ignored".to_owned()),
            _ => Ok(()),
        }
    }

    /// Whether Show Ignored Issues has something to show: the drawing holds an issue (the Ignore menu is greyed while there is none).
    pub(crate) fn show_ignored_verdict(&self) -> std::result::Result<(), String> {
        let doc = self.session.document().ok_or_else(|| "no document open".to_owned())?;
        if doc.validation.issues.is_empty() { Err("the drawing has no issue".to_owned()) } else { Ok(()) }
    }

    /// `window.ignoreIssue {rule, on}`: ignores or stops ignoring the issue selected in the pane (`rule` false) or its rule (`rule` true).
    pub(crate) fn ignore_issue_command(&mut self, rule: bool, on: bool) -> diacraft_engine::Result<()> {
        const ID: &str = "window.ignoreIssue";
        let bad = |msg: String| diacraft_engine::EngineError::BadParams { cmd: ID.to_owned(), msg };
        self.ignore_issue_verdict(&json!({"rule": rule, "on": on}).to_string()).map_err(bad)?;
        let issue = self.ui.panes.issues.selected.ok_or_else(|| bad("no issue is selected in the Issues pane".to_owned()))?;
        let command = match (rule, on) {
            (false, true) => "process.ignore_issue",
            (false, false) => "process.stop_ignoring_issue",
            (true, true) => "process.ignore_rule",
            (true, false) => "process.stop_ignoring_rule",
        };
        self.execute(command, &json!({"issue": issue})).map(|_| ())
    }

    /// `window.showIgnoredIssues`: turns the listing of the ignored issues on or off (`on` absent: the other way than it is).
    pub(crate) fn show_ignored_command(&mut self, on: Option<bool>) -> diacraft_engine::Result<()> {
        let on = match on {
            Some(on) => on,
            None => !self.issues_listed().is_some_and(|l| l.show_ignored),
        };
        self.execute("process.show_ignored", &json!({"on": on})).map(|_| ())
    }

    /// The pane's reading for the window state: `null` unless the pane was drawn in the last frame.
    pub(crate) fn issues_state(&self) -> Value {
        let state = &self.ui.panes.issues;
        let Some(listed) = state.listed.as_ref().filter(|_| state.shown) else { return Value::Null };
        let rows: Vec<Value> = arranged(&listed.issues, state.arrange)
            .into_iter()
            .take(MAX_ROWS)
            .map(|i| {
                json!({
                    "id": i.id, "rule": i.rule, "category": i.category, "page": i.page, "shape": i.shape,
                    "ignored": i.ignored, "ignored_by": i.ignored_by, "note": i.note, "fix": i.fix.as_ref().map(|f| f.action.as_str()),
                })
            })
            .collect();
        json!({
            "issues": rows,
            "ignored": listed.ignored,
            "show_ignored": listed.show_ignored,
            "last_validated": listed.last_validated,
            "status": status_line(listed),
            "selected": state.selected,
            "arrange": state.arrange.word(),
            "checks": state.checks,
            "error": listed.error,
        })
    }

    /// The pane's body: the status line and the check button, the table of the issues, and the fix of the one selected.
    pub(super) fn issues_body(&mut self, ui: &mut Ui, t: &Tokens) {
        self.ui.panes.issues.shown = true;
        let words = |ui: &mut Ui, text: &str, colour: egui::Color32| {
            ui.add(egui::Label::new(RichText::new(text).font(theme::font(size::LABEL)).color(colour)).wrap());
        };
        let Some(listed) = self.issues_listed() else {
            words(ui, "No drawing open.", t.text_dim);
            return;
        };
        ui.horizontal(|ui| {
            let check = text_button(ui, t, "Check Diagram", true, "issues.check");
            self.note("issues.check", check.rect, true);
            if check.clicked()
                && let Err(e) = self.execute("window.checkDiagram", &json!({}))
            {
                self.set_notice(&crate::panes::alt_text::alt_words(&e));
            }
        });
        ui.add_space(4.0);
        if let Some(error) = &listed.error {
            words(ui, error, t.notice_text);
            return;
        }
        let status = ui.add(egui::Label::new(RichText::new(status_line(&listed)).font(theme::font(size::LABEL)).color(t.text)).wrap());
        self.note("issues.status", status.rect, true);
        ui.add_space(6.0);
        self.issue_table(ui, t, &listed);
    }

    /// The column heads and the rows.
    fn issue_table(&mut self, ui: &mut Ui, t: &Tokens, listed: &Listed) {
        let width = ui.available_width();
        let ignored_column = listed.show_ignored;
        let (rule_w, category_w, ignored_w) =
            if ignored_column { (width * 0.5, width * 0.3, width * 0.2) } else { (width * 0.62, width * 0.38, 0.0) };
        let (head, _) = ui.allocate_exact_size(vec2(width, 22.0), Sense::hover());
        let font = theme::font_strong(size::LABEL);
        let painter = ui.painter();
        painter.rect_filled(head, CornerRadius::same(2), t.panel_header_fill);
        painter.text(pos2(head.left() + 6.0, head.center().y), Align2::LEFT_CENTER, "Rule", font.clone(), t.text);
        painter.text(pos2(head.left() + rule_w + 6.0, head.center().y), Align2::LEFT_CENTER, "Category", font.clone(), t.text);
        if ignored_column {
            painter.text(pos2(head.left() + rule_w + category_w + 6.0, head.center().y), Align2::LEFT_CENTER, "Ignored", font, t.text);
        }
        let rows = arranged(&listed.issues, self.ui.panes.issues.arrange);
        if rows.is_empty() {
            let line = if listed.last_validated.is_some() { "No issues." } else { "Choose Check Diagram to list the issues." };
            ui.add(egui::Label::new(RichText::new(line).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
            return;
        }
        let mut chosen: Option<u32> = None;
        let mut menu_for: Option<u32> = None;
        for issue in rows.iter().take(MAX_ROWS) {
            let selected = self.ui.panes.issues.selected == Some(issue.id);
            let (rect, resp) = ui.allocate_exact_size(vec2(width, 22.0), Sense::click());
            let label = if issue.note.is_empty() { issue.rule.clone() } else { format!("{} ({})", issue.rule, issue.note) };
            widgets::name_toggle(&resp, true, selected, &label);
            // The pane is narrow and the rule's words are cut: the pointer on a row shows them whole, with the category.
            let resp = resp.on_hover_text(format!("{label} ({})", issue.category));
            let dim = issue.ignored || !issue.note.is_empty();
            if selected {
                ui.painter().rect_filled(rect, CornerRadius::same(3), t.accent_soft);
                ui.painter().rect_stroke(rect, CornerRadius::same(3), Stroke::new(1.0, t.accent), StrokeKind::Inside);
            } else if issue.ignored {
                ui.painter().rect_filled(rect, CornerRadius::same(3), t.input_fill);
            } else {
                paint_button_bg(ui, rect, &resp, true, false, t, 3);
            }
            let colour = if dim { t.text_dim } else { label_colour(t, true) };
            let font = theme::font(size::LABEL);
            let clip = ui.painter().with_clip_rect(egui::Rect::from_min_size(rect.min, vec2(rule_w - 2.0, rect.height())));
            clip.text(pos2(rect.left() + 6.0, rect.center().y), Align2::LEFT_CENTER, &label, font.clone(), colour);
            let clip =
                ui.painter().with_clip_rect(egui::Rect::from_min_size(pos2(rect.left() + rule_w, rect.top()), vec2(category_w - 2.0, rect.height())));
            clip.text(pos2(rect.left() + rule_w + 6.0, rect.center().y), Align2::LEFT_CENTER, &issue.category, font.clone(), colour);
            if ignored_column && issue.ignored {
                let clip = ui.painter().with_clip_rect(egui::Rect::from_min_size(
                    pos2(rect.left() + rule_w + category_w, rect.top()),
                    vec2(ignored_w - 2.0, rect.height()),
                ));
                clip.text(pos2(rect.left() + rule_w + category_w + 6.0, rect.center().y), Align2::LEFT_CENTER, "Yes", font, colour);
            }
            self.note(format!("issues.row.{}", issue.id), rect, true);
            if resp.clicked() {
                chosen = Some(issue.id);
            }
            if resp.secondary_clicked() {
                menu_for = Some(issue.id);
            }
            self.issue_menu(&resp, issue.id);
            // The row selected shows its one fix button under it.
            if selected && let Some(fix) = &issue.fix {
                self.issue_fix(ui, t, issue, fix);
            }
        }
        let more = rows.len().saturating_sub(MAX_ROWS);
        if more > 0 {
            ui.add(
                egui::Label::new(
                    RichText::new(format!("and {more} more: the command lists them all.")).font(theme::font(size::LABEL)).color(t.text_dim),
                )
                .wrap(),
            );
        }
        // A right click marks the row it is on, as a click does, so the menu's choices work on it.
        if let Some(id) = chosen.or(menu_for)
            && let Err(e) = self.execute("window.showIssue", &json!({"issue": id}))
        {
            self.set_notice(&crate::panes::alt_text::alt_words(&e));
        }
    }

    /// The right-click menu of a row: the ignore choices, Show Ignored Issues, and how the rows are arranged.
    fn issue_menu(&mut self, resp: &egui::Response, id: u32) {
        let t = Tokens::get(&resp.ctx);
        let mut picked: Option<MenuChoice> = None;
        let issue = self.ui.panes.issues.listed.as_ref().and_then(|l| l.issues.iter().find(|i| i.id == id).cloned());
        let show_ignored = self.ui.panes.issues.listed.as_ref().is_some_and(|l| l.show_ignored);
        let arrange = self.ui.panes.issues.arrange;
        resp.context_menu(|ui| {
            ui.set_width(200.0);
            let Some(issue) = &issue else { return };
            let rows = [
                ("Ignore This Issue", !issue.ignored, MenuChoice::Ignore { rule: false, on: true }),
                ("Ignore Rule", issue.ignored_by != "rule", MenuChoice::Ignore { rule: true, on: true }),
                ("Stop Ignoring This Issue", issue.ignored_by == "issue", MenuChoice::Ignore { rule: false, on: false }),
                ("Stop Ignoring Rule", issue.ignored_by == "rule", MenuChoice::Ignore { rule: true, on: false }),
                (if show_ignored { "Hide Ignored Issues" } else { "Show Ignored Issues" }, true, MenuChoice::ShowIgnored),
            ];
            for (label, enabled, choice) in rows {
                if menu_row(self, ui, &t, label, enabled, &format!("issues.menu.{}", label.replace(' ', ""))) {
                    picked = Some(choice);
                    ui.close();
                }
            }
            ui.separator();
            for how in [Arrange::Rules, Arrange::Rule, Arrange::Category, Arrange::Page] {
                let label = how.words();
                if menu_row(self, ui, &t, label, how != arrange, &format!("issues.menu.arrange.{}", how.word())) {
                    picked = Some(MenuChoice::Arrange(how));
                    ui.close();
                }
            }
        });
        let Some(choice) = picked else { return };
        let result = match choice {
            MenuChoice::Ignore { rule, on } => self.ignore_issue_command(rule, on),
            MenuChoice::ShowIgnored => self.show_ignored_command(None),
            MenuChoice::Arrange(how) => {
                self.ui.panes.issues.arrange = how;
                Ok(())
            }
        };
        if let Err(e) = result {
            self.set_notice(&crate::panes::alt_text::alt_words(&e));
        }
    }

    /// The fix of the row selected: its button, and what the button runs.
    fn issue_fix(&mut self, ui: &mut Ui, t: &Tokens, issue: &IssueView, fix: &FixView) {
        // An issue whose shape the drawing no longer has has nothing to fix.
        let enabled = issue.note.is_empty();
        let button = ui
            .horizontal(|ui| {
                ui.add_space(6.0);
                text_button(ui, t, fix.words(), enabled, "issues.fix")
            })
            .inner;
        self.note("issues.fix", button.rect, enabled);
        if std::mem::take(&mut self.ui.panes.issues.reveal) {
            button.scroll_to_me(None);
        }
        if button.clicked() && enabled {
            self.run_issue_fix(issue, fix);
        }
    }

    /// Runs the fix of an issue. **Delete Connector** deletes the connector as Delete does; **Select Both** selects the shape and every shape it overlaps now. No fix runs by itself, and none
    /// changes the list: the next check does.
    fn run_issue_fix(&mut self, issue: &IssueView, fix: &FixView) {
        let result: diacraft_engine::Result<()> = match fix.action.as_str() {
            "delete_connector" => self.execute(&fix.command, &fix.params).map(|_| ()),
            "select_both" => self.execute("process.issue_shapes", &json!({"issue": issue.id})).map(|answer| {
                let shapes: Vec<u32> =
                    answer.get("shapes").and_then(Value::as_array).map(|l| l.iter().filter_map(whole).collect()).unwrap_or_default();
                if let Some(page) = answer.get("page").and_then(whole)
                    && self.current_page() != Some(page)
                {
                    let _ = self.execute("page.select", &json!({"id": page}));
                }
                self.select(&shapes);
            }),
            _ => return,
        };
        if let Err(e) = result {
            self.set_notice(&crate::panes::alt_text::alt_words(&e));
        }
    }

    /// The box that says the check found no issue: "No issues were found." with OK.
    pub(crate) fn no_issues_box(&mut self, ctx: &egui::Context, t: Tokens) {
        let card = crate::ask::Card {
            id: "issues.none",
            heading: "No issues were found.",
            detail: "The drawing breaks none of the rules that are checked.",
            buttons: &[("OK", "issues.none.ok", true)],
            cancel: 0,
        };
        if self.show_card(ctx, t, &card).is_some() {
            self.ui.panes.issues.box_open = false;
        }
    }
}

/// A choice of the right-click menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MenuChoice {
    Ignore { rule: bool, on: bool },
    ShowIgnored,
    Arrange(Arrange),
}

/// One row of the right-click menu: drawn as the other panes' menus are, and answering whether it was clicked.
fn menu_row(app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens, label: &str, enabled: bool, name: &str) -> bool {
    let (rect, row) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), if enabled { Sense::click() } else { Sense::hover() });
    widgets::name_button(&row, enabled, label);
    paint_button_bg(ui, rect, &row, enabled, false, t, 3);
    ui.painter().text(pos2(rect.left() + 12.0, rect.center().y), Align2::LEFT_CENTER, label, theme::font(size::LABEL), label_colour(t, enabled));
    app.note(name.to_owned(), rect, enabled);
    enabled && row.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer() -> Value {
        json!({
            "issues": [
                {"id": 1, "description": "A connector is not glued", "category": "Connectivity", "page": 1, "shape": 5, "ignored": false, "ignored_by": null, "note": null,
                 "fix": {"action": "delete_connector", "command": "shape.delete", "params": {"ids": [5], "page": 1}}},
                {"id": 2, "description": "Overlapping shapes", "category": "Layout", "page": 2, "shape": 7, "ignored": true, "ignored_by": "issue", "note": "shape not found", "fix": null},
                {"description": "no id"},
            ],
            "ignored": 1, "show_ignored": true, "last_validated": "2026-12-09T09:30:00",
        })
    }

    #[test]
    fn an_answer_is_read_as_the_pane_keeps_it_and_a_row_with_no_id_is_left_out() {
        let listed = listed_of(&answer(), 1, 2);
        assert_eq!(listed.issues.len(), 2);
        assert_eq!(listed.issues[0].fix.as_ref().map(FixView::words), Some("Delete Connector"));
        assert_eq!(
            (listed.issues[1].ignored, listed.issues[1].ignored_by.as_str(), listed.issues[1].note.as_str()),
            (true, "issue", "shape not found")
        );
        assert!(listed.issues[1].fix.is_none());
        assert_eq!((listed.ignored, listed.show_ignored), (1, true));
        let empty = listed_of(&json!({}), 0, 0);
        assert!(empty.issues.is_empty() && empty.last_validated.is_none() && !empty.show_ignored);
    }

    #[test]
    fn the_status_line_says_when_and_how_many() {
        let listed = listed_of(&answer(), 0, 0);
        assert_eq!(status_line(&listed), "Last checked 2026-12-09T09:30:00: 1 issue, 1 ignored");
        let none = listed_of(&json!({"issues": []}), 0, 0);
        assert_eq!(status_line(&none), "Not checked yet: 0 issues");
    }

    #[test]
    fn the_rows_are_arranged_by_the_column_asked() {
        let listed = listed_of(&answer(), 0, 0);
        let by = |how| arranged(&listed.issues, how).iter().map(|i| i.id).collect::<Vec<_>>();
        assert_eq!(by(Arrange::Rules), [1, 2]);
        assert_eq!(by(Arrange::Rule), [1, 2]);
        assert_eq!(by(Arrange::Category), [1, 2]);
        assert_eq!(by(Arrange::Page), [1, 2]);
    }

    #[test]
    fn a_fix_has_the_words_of_its_button() {
        let fix = |action: &str| FixView { action: action.to_owned(), command: String::new(), params: Value::Null };
        assert_eq!(fix("delete_connector").words(), "Delete Connector");
        assert_eq!(fix("select_both").words(), "Select Both");
        assert_eq!(fix("other").words(), "Fix");
    }
}
