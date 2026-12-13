//! The Run Report step of the Reports dialog.
//!
//! **What it is.** Run, in the Reports dialog, no longer places the table at once: it opens this step, laid out as the reference's Run Report box: **Select report format**
//! (**Table on the page**, the default, which does what Run did in 0.2.6, and **CSV file**), and for a CSV file **Save report as** with **Browse**, a **Separator** (Comma, Semicolon, Tab) and
//! **Pages** (This page, All pages), then OK and Cancel. OK with a CSV file runs the engine's `report.export` and the window says "Exported <file name>: <n> rows."; a report that
//! matches nothing says so here and the step stays open. The choices of format, separator and pages, and the folder last written to, are kept for the session ([`Choices`]).
//!
//! **Where the file goes.** A typed name with no folder is put in the folder of the drawing's own file, or in the folder last written to; a drawing that has neither asks for a path
//! or Browse. A name with no type gets `.csv` and one with another type is refused in words. A typed name that is already there is replaced by a second OK (the system's own Save
//! dialog, behind Browse, asked already). **In the browser** the file is made in the engine's memory and handed over as an export is (`FileHost::deliver`): the box holds
//! only a file name, and Browse is there where the host has a dialog of its own to name a file.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use diacraft_engine::guard;
use egui::{Context, RichText, Ui, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::save_kinds::{SaveKind, SaveRequest};
use crate::theme::{self, Tokens, size};

/// The one kind of file a report is written as.
const CSV_KIND: SaveKind = SaveKind { label: "CSV file (.csv)", extension: "csv" };

/// The separators, as the engine names them and as the list shows them.
const SEPARATORS: [(&str, &str); 3] = [("comma", "Comma"), ("semicolon", "Semicolon"), ("tab", "Tab")];

/// The most characters the box for the file's name takes.
const PATH_CHARS: usize = 1024;

/// What the step keeps from one run to the next, for the session.
#[derive(Clone, Debug, PartialEq)]
pub struct Choices {
    /// CSV file, and not Table on the page.
    pub(crate) csv: bool,
    /// `comma`, `semicolon` or `tab`.
    pub(crate) separator: &'static str,
    /// All pages, and not This page.
    pub(crate) all_pages: bool,
    /// The folder the last report was written to.
    pub(crate) folder: Option<PathBuf>,
}

impl Default for Choices {
    fn default() -> Choices {
        Choices { csv: false, separator: "comma", all_pages: false, folder: None }
    }
}

/// The step while it is open.
pub(crate) struct RunStep {
    pub(crate) csv: bool,
    pub(crate) path: String,
    pub(crate) separator: &'static str,
    pub(crate) all_pages: bool,
    pub(crate) message: Option<String>,
    /// The path came from the system's Save dialog, which asked about replacing a file already.
    browsed: bool,
    /// A typed file that is already there, which the next OK replaces.
    replace: Option<String>,
    /// The place in the engine's memory a host's own dialog named (the browser), for the name in the box.
    hosted: Option<PathBuf>,
    /// The Save dialog that is running is a host's: its answer is a place in the engine's memory.
    host_pick: bool,
    /// The Save dialog, running on its thread.
    pick: Option<Receiver<Option<PathBuf>>>,
}

impl RunStep {
    pub(crate) fn new(choices: &Choices, path: String) -> RunStep {
        RunStep {
            csv: choices.csv,
            path,
            separator: choices.separator,
            all_pages: choices.all_pages,
            message: None,
            browsed: false,
            replace: None,
            hosted: None,
            host_pick: false,
            pick: None,
        }
    }

    /// What the window state says of the step: `{format, path, separator, pages, message}`.
    pub(crate) fn state(&self) -> Value {
        json!({
            "format": if self.csv { "csv" } else { "table" },
            "path": self.path,
            "separator": self.separator,
            "pages": if self.all_pages { "all" } else { "this" },
            "message": self.message,
        })
    }

    /// The Save dialog's answer, when it comes.
    pub(crate) fn take_pick(&mut self, ctx: &Context) {
        let Some(rx) = &self.pick else { return };
        match rx.try_recv() {
            Ok(Some(path)) => {
                self.pick = None;
                match path.file_name().filter(|_| self.host_pick) {
                    // A host's own dialog named a file in the engine's memory: the box shows its name alone.
                    Some(name) => {
                        self.path = name.to_string_lossy().into_owned();
                        self.hosted = Some(path);
                    }
                    None => {
                        self.path = path.to_string_lossy().into_owned();
                        self.hosted = None;
                    }
                }
                self.browsed = true;
                self.replace = None;
                self.message = None;
            }
            Ok(None) | Err(TryRecvError::Disconnected) => self.pick = None,
            Err(TryRecvError::Empty) => ctx.request_repaint_after(std::time::Duration::from_millis(250)),
        }
    }

    /// The box was edited: what was chosen with Browse no longer stands.
    fn edited(&mut self) {
        self.browsed = false;
        self.replace = None;
        self.hosted = None;
        self.message = None;
    }
}

/// What the step's controls asked for in one frame.
#[derive(Default)]
pub(crate) struct StepAsked {
    pub(crate) ok: bool,
    pub(crate) cancel: bool,
    pub(crate) browse: bool,
}

/// Draws the step's controls, noting each as an element for the window state.
pub(crate) fn draw_step(ui: &mut Ui, t: &Tokens, step: &mut RunStep, can_browse: bool, seen: &mut Vec<(String, egui::Rect, bool)>) -> StepAsked {
    let mut asked = StepAsked::default();
    let label = |text: &str| RichText::new(text.to_owned()).font(theme::font(size::LABEL)).color(t.text);
    ui.label(RichText::new("Run Report").font(theme::font(size::TAB + 1.0)).color(t.text));
    ui.add_space(6.0);
    ui.label(RichText::new("Select report format").font(theme::font(size::LABEL)).color(t.text_dim));
    for (csv, name, words) in [(false, "table", "Table on the page"), (true, "csv", "CSV file")] {
        let r = ui.radio(step.csv == csv, label(words));
        seen.push((format!("runreport.format.{name}"), r.rect, true));
        if r.clicked() {
            step.csv = csv;
            step.message = None;
        }
    }
    if step.csv {
        ui.add_space(6.0);
        ui.label(RichText::new("Save report as").font(theme::font(size::LABEL)).color(t.text_dim));
        ui.horizontal(|ui| {
            let room = (ui.available_width() - if can_browse { 96.0 } else { 0.0 }).max(80.0);
            let edit = ui.add(egui::TextEdit::singleline(&mut step.path).desired_width(room).char_limit(PATH_CHARS).font(theme::font(size::LABEL)));
            edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "runreport.path"));
            seen.push(("runreport.path".to_owned(), edit.rect, true));
            if edit.changed() {
                step.edited();
            }
            if can_browse {
                let b = ui.add_enabled(step.pick.is_none(), egui::Button::new(label("Browse...")).min_size(vec2(84.0, 22.0)));
                seen.push(("runreport.browse".to_owned(), b.rect, step.pick.is_none()));
                if b.clicked() {
                    asked.browse = true;
                }
            }
        });
        ui.add_space(6.0);
        ui.label(RichText::new("Separator").font(theme::font(size::LABEL)).color(t.text_dim));
        ui.horizontal(|ui| {
            for (word, words) in SEPARATORS {
                let r = ui.radio(step.separator == word, label(words));
                seen.push((format!("runreport.separator.{word}"), r.rect, true));
                if r.clicked() {
                    step.separator = word;
                }
            }
        });
        ui.add_space(6.0);
        ui.label(RichText::new("Pages").font(theme::font(size::LABEL)).color(t.text_dim));
        ui.horizontal(|ui| {
            for (all, name, words) in [(false, "this", "This page"), (true, "all", "All pages")] {
                let r = ui.radio(step.all_pages == all, label(words));
                seen.push((format!("runreport.pages.{name}"), r.rect, true));
                if r.clicked() {
                    step.all_pages = all;
                }
            }
        });
    }
    ui.add_space(4.0);
    if let Some(message) = &step.message {
        let said = ui.add(egui::Label::new(RichText::new(message).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        seen.push(("runreport.message".to_owned(), said.rect, true));
        ui.add_space(4.0);
    }
    ui.horizontal(|ui| {
        // The step is the Reports dialog's tab `run` (`help/context.rs`): its help button and F1 open the topic's CSV section.
        crate::widgets::dialog_help(ui, "reports", Some("run"));
        for (words, key, primary) in [("OK", "runreport.ok", true), ("Cancel", "runreport.cancel", false)] {
            let b = ui.add(egui::Button::new(label(words)).min_size(vec2(84.0, 26.0)));
            seen.push((key.to_owned(), b.rect, true));
            if b.clicked() {
                if primary { asked.ok = true } else { asked.cancel = true }
            }
        }
    });
    asked
}

/// The name a report's file is first called: the report's own name with `.csv`.
fn default_name(name: &str) -> String {
    format!("{name}.csv")
}

/// The file name part of `typed`, the whole of it when it holds no separator.
fn file_part(typed: &str) -> &str {
    Path::new(typed.trim()).file_name().and_then(|n| n.to_str()).unwrap_or(typed.trim())
}

impl DiacraftApp {
    /// The path the box starts with: the report's name with `.csv`, in the folder last written to or in the folder of the drawing's file. In the browser, the name alone.
    pub(crate) fn default_report_path(&self, report_name: &str) -> String {
        let name = default_name(report_name);
        if self.has_file_host() {
            return name;
        }
        let folder = self.ui.report_run.folder.clone().or_else(|| self.session().path().and_then(Path::parent).map(Path::to_path_buf));
        match folder {
            Some(folder) if !folder.as_os_str().is_empty() => folder.join(&name).to_string_lossy().into_owned(),
            _ => name,
        }
    }

    /// Whether the step has a Save dialog to offer behind Browse: the app's, or the browser host's own.
    pub(crate) fn can_browse_report(&self) -> bool {
        match &self.hosting.host {
            Some(host) => host.names_saves(),
            None => self.exporting.csv_picker.is_some(),
        }
    }

    /// Browse: asks for a file with the dialog, on a thread of its own as every file dialog is.
    pub(crate) fn browse_report_file(&mut self, ctx: &Context) {
        let Some(typed) = self.ui.reports_dialog.as_ref().and_then(|d| d.step.as_ref()).map(|s| s.path.clone()) else { return };
        let name = match file_part(&typed) {
            "" => "report.csv".to_owned(),
            other => other.to_owned(),
        };
        let hosted = self.hosting.host.is_some();
        let pick = if let Some(host) = self.hosting.host.clone() {
            if !host.names_saves() {
                return;
            }
            Some(host.choose_save(ctx, &SaveRequest { name, kinds: vec![CSV_KIND], directory: None }))
        } else if let Some(picker) = self.exporting.csv_picker.clone() {
            let (tx, rx) = channel();
            let wake = ctx.clone();
            let spawned = std::thread::Builder::new().name("diacraft-report-dialog".into()).spawn(move || {
                // A dialog that panics is no file chosen.
                let chosen = guard::catch_panic(|| picker(name)).ok().flatten();
                let _ = tx.send(chosen);
                wake.request_repaint();
            });
            match spawned {
                Ok(_) => Some(rx),
                Err(e) => {
                    self.say_in_step(&format!("The file dialog could not be started: {e}"));
                    None
                }
            }
        } else {
            None
        };
        if let Some(step) = self.ui.reports_dialog.as_mut().and_then(|d| d.step.as_mut()) {
            step.pick = pick;
            step.host_pick = hosted;
        }
    }

    fn say_in_step(&mut self, words: &str) {
        if let Some(step) = self.ui.reports_dialog.as_mut().and_then(|d| d.step.as_mut()) {
            step.message = Some(words.to_owned());
        }
    }

    /// OK: a table is placed on the page as Run placed it in 0.2.6, and a CSV file is written by `report.export`.
    pub(crate) fn run_report_step(&mut self, ctx: &Context) {
        let Some(csv) = self.ui.reports_dialog.as_ref().and_then(|d| d.step.as_ref()).map(|s| s.csv) else { return };
        if csv {
            self.export_report_csv(ctx);
        } else {
            self.run_reports_table();
        }
    }

    /// Where a name typed in the box is written: its folder, its type, and in the browser a place in the engine's memory. The words of a refusal, otherwise.
    fn report_target(&self, step_path: &str, hosted: Option<&Path>) -> Result<String, String> {
        let typed = step_path.trim();
        if typed.is_empty() {
            return Err("Type a name for the report's file, or choose one with Browse.".to_owned());
        }
        if self.has_file_host() {
            let name = with_csv_type(file_part(typed))?;
            let place = match hosted {
                Some(place) if place.file_name().and_then(|n| n.to_str()) == Some(name.as_str()) => place.to_path_buf(),
                _ => crate::file_host::place(&name),
            };
            return Ok(place.to_string_lossy().into_owned());
        }
        let named = with_csv_type(typed)?;
        let path = Path::new(&named);
        if path.is_absolute() {
            return Ok(named);
        }
        // A name with no folder goes beside the drawing, or where the last report went.
        let folder = self.ui.report_run.folder.clone().or_else(|| self.session().path().and_then(Path::parent).map(Path::to_path_buf));
        match folder.filter(|f| !f.as_os_str().is_empty()) {
            Some(folder) => Ok(folder.join(path).to_string_lossy().into_owned()),
            None => Err("This drawing has no folder yet: type the whole path of the file, or choose it with Browse.".to_owned()),
        }
    }

    /// OK with a CSV file: runs `report.export` for the report chosen, on the page on view or on every page.
    fn export_report_csv(&mut self, ctx: &Context) {
        let Some(page) = self.current_page() else { return };
        let Some((chosen, typed, separator, all_pages, browsed, replace, hosted)) = self.ui.reports_dialog.as_ref().and_then(|d| {
            let step = d.step.as_ref()?;
            Some((d.chosen, step.path.clone(), step.separator, step.all_pages, step.browsed, step.replace.clone(), step.hosted.clone()))
        }) else {
            return;
        };
        let target = match self.report_target(&typed, hosted.as_deref()) {
            Ok(target) => target,
            Err(words) => {
                self.say_in_step(&words);
                return;
            }
        };
        let name = shown_name(&target);
        // A typed file that is there is replaced only once the person has said so, by choosing OK again (a file chosen with Browse was asked about by the dialog).
        if !browsed && !self.has_file_host() && Path::new(&target).exists() && replace.as_deref() != Some(target.as_str()) {
            if let Some(step) = self.ui.reports_dialog.as_mut().and_then(|d| d.step.as_mut()) {
                step.replace = Some(target.clone());
                step.message = Some(format!("{name} is already there. Choose OK again to replace it."));
            }
            return;
        }
        let mut params = json!({"report": chosen, "path": target, "separator": separator});
        if all_pages {
            params["scope"] = json!("all");
        } else {
            params["page"] = json!(page);
        }
        match self.execute("report.export", &params) {
            Ok(answer) => {
                let rows = answer["rows"].as_u64().unwrap_or(0);
                if rows == 0 {
                    let words = answer["message"].as_str().unwrap_or("Nothing matches the report, so no file was written.").to_owned();
                    self.say_in_step(&words);
                    return;
                }
                self.close_reports_dialog();
                if let Some(folder) = Path::new(&target).parent().filter(|p| !p.as_os_str().is_empty() && !self.has_file_host()) {
                    self.ui.report_run.folder = Some(folder.to_path_buf());
                }
                self.ui.report_run.csv = true;
                self.ui.report_run.separator = SEPARATORS.iter().map(|s| s.0).find(|s| *s == separator).unwrap_or("comma");
                self.ui.report_run.all_pages = all_pages;
                let head = format!("Exported {name}: {rows} {}.", if rows == 1 { "row" } else { "rows" });
                let tail = if answer["cut"].as_bool() == Some(true) { "The report stopped at a limit." } else { "" };
                self.set_notice(&if tail.is_empty() { head.clone() } else { format!("{head} {tail}") });
                // In the browser the engine wrote the file in memory: it is handed to the person now.
                self.hand_over(ctx, Path::new(&target), &head, tail);
            }
            Err(e) => {
                let words = crate::export::export_failure_text(&name, &e);
                self.say_in_step(&words);
            }
        }
    }
}

/// The name of the file at `target`, as the window tells it.
fn shown_name(target: &str) -> String {
    diacraft_engine::shown(file_part(target), 64)
}

/// `name` with `.csv` added when it has no type, as the words of a refusal when it has another.
fn with_csv_type(name: &str) -> Result<String, String> {
    let name = name.trim_end_matches('.');
    match Path::new(name).extension().and_then(|e| e.to_str()) {
        None => Ok(format!("{name}.csv")),
        Some(extension) if extension.eq_ignore_ascii_case("csv") => Ok(name.to_owned()),
        Some(extension) => {
            Err(format!("A report is written as CSV, and \".{}\" is not that type. Name the file with .csv.", diacraft_engine::shown(extension, 16)))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_without_a_type_gets_csv_and_another_type_is_refused() {
        assert_eq!(with_csv_type("report"), Ok("report.csv".to_owned()));
        assert_eq!(with_csv_type("report."), Ok("report.csv".to_owned()));
        assert_eq!(with_csv_type("a/b/Report.CSV"), Ok("a/b/Report.CSV".to_owned()));
        let refused = with_csv_type("report.txt").unwrap_err();
        assert!(refused.contains(".txt") && refused.contains(".csv"), "{refused}");
    }

    #[test]
    fn the_file_name_of_a_path_is_its_last_part() {
        assert_eq!(file_part("/home/a/Asset report.csv"), "Asset report.csv");
        assert_eq!(file_part("  plain.csv "), "plain.csv");
        assert_eq!(file_part(""), "");
    }

    #[test]
    fn the_step_says_what_it_holds() {
        let mut step = RunStep::new(&Choices::default(), "a.csv".to_owned());
        assert_eq!(step.state(), json!({"format": "table", "path": "a.csv", "separator": "comma", "pages": "this", "message": null}));
        step.csv = true;
        step.all_pages = true;
        step.separator = "tab";
        step.message = Some("words".to_owned());
        assert_eq!(step.state(), json!({"format": "csv", "path": "a.csv", "separator": "tab", "pages": "all", "message": "words"}));
        step.edited();
        assert!(step.message.is_none());
    }
}
