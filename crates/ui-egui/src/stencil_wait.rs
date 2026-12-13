//! A new drawing or a file that waits for several stencils' files in the browser (of the stencils-on-demand design).
//!
//! * **Templates wait**. File > New from a template whose stencils, or the stencils of the masters its seed drops, are not all here first shows a card, "Loading 3 stencils for
//!   Office Layout…", with **Cancel**. The engine gives the list ([`diacraft_engine::template::needs`]), and the window asks for each file (a stencil that failed once more) and runs
//!   `file.new {template}` when every one is ready or failed. A failed stencil does not stop the drawing: it opens, the stencil shows its failure in the Shapes window, and a seed master
//!   from it is left out, as the drawing's warnings say (the status bar shows them). `file.new` that answers `not_loaded` however it was run (a program) waits the same way, for the
//!   template's whole list and the stencil it named.
//! * **The template setup waits the same way** (`startup_wizard.rs`): Finish shows the card for the files its template needs, and for the file of a stencil its import turns out to need;
//!   the setup is run when they have come, and Cancel goes back to it with what the person entered. A stencil the import needs that could not be loaded says why in the setup.
//! * **A file whose reading waits for a stencil's file** (a draw.io diagram whose library shapes are drawn with a master of a stencil not here yet, issue #32) is kept, the same card says
//!   "Loading 1 stencil for flow.drawio…", and the file is read again when the file of the stencil has come or failed.
//! * **The drawing's prefetch** is in `stencil_host.rs`: after a drawing opens, the files of its stencils are asked for one at a time, behind every other request.
//!
//! The desktop, the command line and the MCP server read the files inside the command, and never wait: a window without a [`crate::StencilHost`] never shows the card.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::Sender;

use diacraft_engine::stencil::store::{self, LoadState};
use diacraft_engine::{EngineError, template};
use egui::{Context, vec2};
use serde_json::Value;

use crate::app::DiacraftApp;
use crate::control::ControlReply;
use crate::file_open::{OpenKind, Origin};
use crate::help::ScreenTips as _;
use crate::theme::{self, Tokens, size};

/// What runs when every stencil a [`Gathering`] waits for is ready or failed.
pub(crate) enum Resume {
    /// A command, run again as the window ran it: `file.new` with a template, `file.open` of a path.
    Command { id: String, params: Value },
    /// A file the window reads as it reads one the person opened (`file_open.rs`): read again from the start.
    Open { name: String, path: PathBuf, kind: OpenKind, origin: Origin, reply: Option<Sender<ControlReply>> },
    /// The template setup's Finish, with its completed parameters (`startup_wizard.rs`).
    Setup(Arc<Value>),
}

/// A new drawing or a file that waits for several stencils' files, with the card.
pub(crate) struct Gathering {
    /// What the card names: the template's name, or the file's.
    pub(crate) what: String,
    /// The stencils it waits for, each once.
    stencils: Vec<String>,
    resume: Resume,
    /// The drawing on view when it began, and its revision: a drawing that changed meanwhile (a program's edit) drops the wait, as a waiting command is dropped.
    drawing: u32,
    revision: u64,
    /// How many times what it runs has been run again after a wait.
    reruns: u8,
}

/// What the card and the status bar say while `count` stencils are still on their way for `what`.
pub fn gathering_words(count: usize, what: &str) -> String {
    format!("Loading {count} stencil{} for {what}…", if count == 1 { "" } else { "s" })
}

/// How many of `stencils` are still on their way (neither ready nor failed).
fn pending(stencils: &[String]) -> usize {
    stencils.iter().filter(|id| matches!(store::load_state(id), LoadState::Idle | LoadState::Loading)).count()
}

impl DiacraftApp {
    /// Whether a new drawing or a file waits for stencils' files, with the card (for a test and `ui.inspect`).
    pub fn is_gathering_stencils(&self) -> bool {
        self.ui.stencil_files.gathering.is_some()
    }

    /// The words of the card while one is shown.
    pub fn gathering_words(&self) -> Option<String> {
        self.ui.stencil_files.gathering.as_ref().map(|g| gathering_words(pending(&g.stencils).max(1), &g.what))
    }

    /// File > New from a template (`params`: `file.new`'s, with `template` and `units`): in the browser, the files of the stencils it needs that are not here are asked for and the card
    /// shown. → whether it waits; `false` (no host, a template that is not built in, every file here) means the caller runs `file.new` now.
    pub(crate) fn wait_for_template(&mut self, params: &Value) -> bool {
        if self.stencil_host.is_none() {
            return false;
        }
        let Some(spec) = params.get("template").and_then(Value::as_str).and_then(template::find) else { return false };
        let Ok(units) = template::requested_units(params) else { return false };
        let missing: Vec<String> =
            template::needs(spec.id, units).into_iter().filter(|id| store::load_state(id) != LoadState::Ready).map(str::to_owned).collect();
        if missing.is_empty() {
            return false;
        }
        self.gather(spec.name.to_owned(), missing, Resume::Command { id: "file.new".to_owned(), params: params.clone() }, 0);
        true
    }

    /// Finish in the template setup (`params`: its `file.new`'s): in the browser, the files of the stencils its template needs that are not here are asked for and the card shown,
    /// as File > New from a template does. → whether it waits; `false` means the setup runs now.
    pub(crate) fn wait_for_setup(&mut self, params: &Arc<Value>) -> bool {
        if self.stencil_host.is_none() {
            return false;
        }
        let Some(spec) = params.get("template").and_then(Value::as_str).and_then(template::find) else { return false };
        let Ok(units) = template::requested_units(params) else { return false };
        let missing: Vec<String> =
            template::needs(spec.id, units).into_iter().filter(|id| store::load_state(id) != LoadState::Ready).map(str::to_owned).collect();
        if missing.is_empty() {
            return false;
        }
        self.gather(spec.name.to_owned(), missing, Resume::Setup(Arc::clone(params)), 0);
        true
    }

    /// The template setup's drawing turned out to need `stencil` (`reruns` waits so far): it waits for its file with the card, and runs again.
    pub(crate) fn gather_for_setup(&mut self, params: Arc<Value>, stencil: &str, reruns: u8) {
        let what = params
            .get("template")
            .and_then(Value::as_str)
            .and_then(template::find)
            .map_or_else(|| "the new drawing".to_owned(), |spec| spec.name.to_owned());
        self.gather(what, vec![stencil.to_owned()], Resume::Setup(params), reruns);
    }

    /// The wait of a template setup that is closed ends with it.
    pub(crate) fn forget_setup_wait(&mut self) {
        if self.ui.stencil_files.gathering.as_ref().is_some_and(|g| matches!(g.resume, Resume::Setup(_))) {
            self.cancel_gathering();
        }
    }

    /// `file.new` or `file.open`, run with `params`, answered `not_loaded` for `stencil` (`reruns` times run again so far): it waits for every stencil it needs, with the card. A template's
    /// whole list is waited for, not only the stencil that was named, so that the command runs again once (the stop-gap of ran it once for each stencil).
    pub(crate) fn gather_for_command(&mut self, id: &str, params: &Value, stencil: &str, reruns: u8) {
        let template = params.get("template").and_then(Value::as_str);
        let spec = template.and_then(template::find);
        let units = template::requested_units(params).unwrap_or_else(|_| template::system_units());
        let mut stencils: Vec<String> = spec.map(|spec| template::needs(spec.id, units)).unwrap_or_default().into_iter().map(str::to_owned).collect();
        if !stencils.iter().any(|s| s == stencil) {
            stencils.push(stencil.to_owned());
        }
        let what = match (id, spec) {
            (_, Some(spec)) => spec.name.to_owned(),
            ("file.open", None) => params
                .get("path")
                .and_then(Value::as_str)
                .map_or_else(|| "the file".to_owned(), |p| crate::file_open::name_of(std::path::Path::new(p))),
            _ => "the new drawing".to_owned(),
        };
        // Only the stencils still to come, and the one named: a stencil that failed before is asked for once more.
        stencils.retain(|s| s == stencil || store::load_state(s) != LoadState::Ready);
        self.gather(what, stencils, Resume::Command { id: id.to_owned(), params: params.clone() }, reruns);
    }

    /// A file the window read answered `not_loaded` for `stencil` (a draw.io diagram whose library shapes need it): it is kept, and read again when the file has come.
    pub(crate) fn gather_for_open(
        &mut self,
        stencil: &str,
        name: String,
        path: PathBuf,
        kind: OpenKind,
        origin: Origin,
        reply: Option<Sender<ControlReply>>,
    ) {
        let reruns = self.ui.stencil_files.open_reruns;
        self.gather(name.clone(), vec![stencil.to_owned()], Resume::Open { name, path, kind, origin, reply }, reruns);
    }

    /// Starts waiting for `stencils`: each file is asked for (one that failed, once more), the status bar says so, and the card is shown.
    fn gather(&mut self, what: String, stencils: Vec<String>, resume: Resume, reruns: u8) {
        for id in &stencils {
            match store::load_state(id) {
                LoadState::Failed(_) => store::retry(id),
                LoadState::Idle => store::request(id),
                LoadState::Ready | LoadState::Loading => {}
            }
        }
        let words = gathering_words(pending(&stencils).max(1), &what);
        self.ui.stencil_files.gathering =
            Some(Gathering { what, stencils, resume, drawing: self.drawing_number, revision: self.session.revision(), reruns });
        self.set_loading_notice(&words);
    }

    /// Each frame: when every stencil is ready or failed, what waited runs; until then the status bar's words follow the count. A drawing that changed meanwhile drops the wait.
    pub(crate) fn advance_gathering(&mut self, ctx: &Context) {
        let Some(gathering) = self.ui.stencil_files.gathering.as_ref() else { return };
        if self.drawing_number != gathering.drawing || self.session.revision() != gathering.revision {
            self.cancel_gathering();
            return;
        }
        let left = pending(&gathering.stencils);
        if left > 0 {
            let words = gathering_words(left, &gathering.what);
            if self.notice() != Some(words.as_str()) {
                self.set_loading_notice(&words);
            }
            return;
        }
        let Some(gathering) = self.ui.stencil_files.gathering.take() else { return };
        self.clear_gathering_notice();
        let reruns = gathering.reruns.saturating_add(1);
        // The stencils that could not be had, in their words: a setup that needs one says so instead of waiting for it again.
        let failed: Vec<(String, String)> = gathering
            .stencils
            .iter()
            .filter_map(|id| match store::load_state(id) {
                LoadState::Failed(failure) => Some((id.clone(), failure.to_string())),
                _ => None,
            })
            .collect();
        match gathering.resume {
            Resume::Setup(params) => self.run_setup(ctx, params, failed, reruns),
            Resume::Command { id, params } => {
                self.ui.stencil_files.rerun = reruns;
                let done = self.execute(&id, &params);
                self.ui.stencil_files.rerun = 0;
                match done {
                    // What the drawing's warnings say (a stencil not opened, a seed shape left out) is said in the status bar.
                    Ok(answer) if id == "file.new" => {
                        let said: Vec<&str> = answer
                            .get("warnings")
                            .and_then(Value::as_array)
                            .map(|list| list.iter().filter_map(Value::as_str).collect())
                            .unwrap_or_default();
                        if !said.is_empty() {
                            self.set_drawing_notice(&said.join(" "));
                        }
                    }
                    Ok(_) => {}
                    // It waits again, for a stencil it did not name before (`gather_for_command`).
                    Err(EngineError::NotLoaded { .. }) => {}
                    Err(error) => self.set_notice(&error.to_string()),
                }
            }
            Resume::Open { path, kind, origin, reply, .. } => {
                self.ui.stencil_files.open_reruns = reruns;
                if let Err(message) = self.start_open_as(ctx, path, reply, kind, origin) {
                    self.ui.stencil_files.open_reruns = 0;
                    self.set_notice(&message);
                }
            }
        }
        ctx.request_repaint();
    }

    /// Cancel (the card's button, Escape): the wait ends and nothing is made. The drawing on view stays as it was; a file that waited is let go, and a program waiting for it is told.
    pub(crate) fn cancel_gathering(&mut self) {
        let Some(gathering) = self.ui.stencil_files.gathering.take() else { return };
        self.clear_gathering_notice();
        if let Resume::Open { name, path, reply, .. } = gathering.resume {
            self.ui.stencil_files.open_reruns = 0;
            self.release_file(&path);
            if let Some(reply) = reply {
                let _ = reply.send(Err(format!("Opening {name} was cancelled.")));
            }
            self.set_drawing_notice(&format!("Cancelled opening {name}."));
        }
    }

    /// The status bar's "Loading …" of the wait goes, if it is what the status bar says.
    fn clear_gathering_notice(&mut self) {
        if self.notice().is_some_and(|text| text.starts_with("Loading ")) {
            self.notice = None;
        }
    }

    /// The card while a new drawing or a file waits for stencils' files: a modal over the window (the File view or the drawing), the words with a spinner, and Cancel. Escape is Cancel.
    pub(crate) fn gathering_card(&mut self, ctx: &Context, t: Tokens) {
        let Some(text) = self.gathering_words() else { return };
        let area = self.ui.canvas_rect.unwrap_or_else(|| ctx.content_rect());
        let mut cancelled = false;
        let modal =
            egui::Modal::new(egui::Id::unique("card_loading_stencils")).backdrop_color(t.scrim).frame(DiacraftApp::card_frame(&t)).show(ctx, |ui| {
                // The words wrap inside the room there is, and Cancel sits under them, so that a long name or a narrow window cuts nothing off.
                ui.set_max_width((area.width() - 80.0).clamp(160.0, 420.0));
                ui.horizontal_top(|ui| {
                    ui.add(egui::Spinner::new().color(t.accent));
                    let label = ui.add(egui::Label::new(egui::RichText::new(&text).font(theme::font(size::TAB)).color(t.text)).wrap());
                    label.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &text));
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    crate::widgets::dialog_help(ui, "card_loading_stencils", None);
                    let cancel = ui.add(egui::Button::new(egui::RichText::new("Cancel").font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                    self.note("loading.cancel", cancel.rect, true);
                    if cancel.screen_tip("Stop waiting for the stencils and make nothing (Esc)").clicked() {
                        cancelled = true;
                    }
                });
            });
        crate::ask::keep_centred(ctx, modal.response.rect);
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            cancelled = true;
        }
        if cancelled {
            self.cancel_gathering();
        }
    }
}
