//! What the Data Selector (`data_selector.rs`) and Quick Import (`quick_import.rs`) share: the box that holds a file's path, with the files used
//! before and Browse...; the kind of a file told by its name; `data.preview` as the window reads it; and the External Data window, which an import brings up.
//!
//! **The window opens no file.** A path typed or chosen is read by the engine's commands (`data.preview`, `data.import`), which hold it to their caps. In the browser there is no path: the page's
//! chooser puts the file's bytes in the engine's memory under a name (`file_host.rs`), and the box lets the file go when the dialog does.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use diacraft_engine::{EngineError, guard};
use egui::{ComboBox, Rect, RichText, TextEdit, Ui, vec2};
use serde_json::{Value, json};

use crate::FilePicker;
use crate::app::DiacraftApp;
use crate::file_host::{FileHost, Want};
use crate::theme::{self, Tokens, size};
use crate::widgets;

/// The most files kept to offer again.
pub(crate) const MOST_RECENT: usize = 10;

/// The most characters a path box takes.
const PATH_MAX: usize = 4_096;

/// The most entries of a list read from the settings that are looked at: the list is brought to [`MOST_RECENT`], so a file that holds more costs no more.
const MOST_SCANNED: usize = 64;

/// The command of the External Data window. The window task that builds it names it so.
const SHOW_EXTERNAL_DATA: &str = "window.externalData";

/// What the box says when there is no chooser to open.
const NO_CHOOSER: &str = "Browse needs a file dialog, which this build does not have: type the path of the file.";

/// What a file is to a data set, as `data.import` names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum FileKind {
    /// A workbook (`.xlsx` or `.xlsm`).
    #[default]
    Workbook,
    /// A text file with a delimiter (`.csv`, `.tsv` or `.txt`).
    Text,
}

impl FileKind {
    /// The word of `data.import`'s `kind`.
    pub(crate) fn word(self) -> &'static str {
        match self {
            FileKind::Workbook => "xlsx",
            FileKind::Text => "csv",
        }
    }

    /// The kind a file's name says it is. The old workbook forms are workbooks too, so that the engine refuses them in words that name the forms it reads.
    pub(crate) fn of_path(path: &str) -> FileKind {
        let extension = Path::new(path).extension().and_then(|e| e.to_str()).unwrap_or_default();
        if ["xlsx", "xlsm", "xlsb", "xls", "xlw"].iter().any(|known| extension.eq_ignore_ascii_case(known)) {
            FileKind::Workbook
        } else {
            FileKind::Text
        }
    }
}

/// Which files a box takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Wanted {
    Workbook,
    Text,
    /// Any file a data set is read from (Quick Import's box).
    Any,
}

impl Wanted {
    fn takes(self, path: &str) -> bool {
        match self {
            Wanted::Workbook => FileKind::of_path(path) == FileKind::Workbook,
            Wanted::Text => FileKind::of_path(path) == FileKind::Text,
            Wanted::Any => true,
        }
    }

    pub(crate) fn want(self) -> Want {
        match self {
            Wanted::Workbook => Want::DataWorkbook,
            Wanted::Text => Want::DataText,
            Wanted::Any => Want::DataFile,
        }
    }
}

/// The desktop app's native choosers of a file a data set is read from (`DiacraftApp::with_data_pickers`): a workbook, a text file, and either.
#[derive(Clone)]
pub struct DataPickers {
    pub workbook: FilePicker,
    pub text: FilePicker,
    pub any: FilePicker,
}

impl DataPickers {
    fn of(&self, wanted: Wanted) -> FilePicker {
        match wanted {
            Wanted::Workbook => Arc::clone(&self.workbook),
            Wanted::Text => Arc::clone(&self.text),
            Wanted::Any => Arc::clone(&self.any),
        }
    }
}

/// The files imported before, newest first, offered by the arrow of a path box. **On the desktop they are kept with the person's settings** (`[interface] data_files`, `prefs_host.rs`): the
/// list is read when the window gets its settings and written when a file is remembered, so that a new run offers the files of the one before. A file that no longer exists stays in the list.
/// A window with no settings, and the browser, keep it for this run only, and a file of the browser is never kept, since its bytes go when the dialog does. This is the one place that decides
/// the order, the cap and which files are kept.
#[derive(Default)]
pub(crate) struct Recent(Vec<String>);

/// The files of `list` a box can offer again, as the settings may hold them: trimmed, none empty, none with a control character, none longer than a box takes, each once (its first place, the
/// newest, stands) and at most [`MOST_RECENT`].
pub(crate) fn tidy_files(list: &[String]) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    for path in list.iter().take(MOST_SCANNED) {
        let path = path.trim();
        let too_long = path.chars().nth(PATH_MAX).is_some();
        if path.is_empty() || too_long || path.chars().any(char::is_control) || kept.iter().any(|known| known == path) {
            continue;
        }
        kept.push(path.to_owned());
        if kept.len() >= MOST_RECENT {
            break;
        }
    }
    kept
}

impl Recent {
    /// The list the settings hold, brought to what the window keeps.
    pub(crate) fn from_stored(list: &[String]) -> Recent {
        Recent(tidy_files(list))
    }

    /// The files kept, newest first.
    pub(crate) fn paths(&self) -> &[String] {
        &self.0
    }

    fn remember(&mut self, path: &str) {
        if path.is_empty() {
            return;
        }
        self.0.retain(|known| known != path);
        self.0.insert(0, path.to_owned());
        self.0.truncate(MOST_RECENT);
    }

    /// The files a box that takes `wanted` offers.
    pub(crate) fn offered(&self, wanted: Wanted) -> Vec<String> {
        self.0.iter().filter(|path| wanted.takes(path)).cloned().collect()
    }
}

/// What a path box was asked for in one frame.
#[derive(Default)]
pub(crate) struct Asked {
    /// The path was typed or chosen from the list.
    pub changed: bool,
    pub browse: bool,
}

/// A file the browser holds in memory, and the page that holds it.
type Held = (Arc<dyn FileHost>, PathBuf);

/// A chooser that is open: the page that will answer it in the browser, and where the answer comes.
type Choosing = (Option<Arc<dyn FileHost>>, Receiver<Option<PathBuf>>);

/// A box that holds the path of a file.
#[derive(Default)]
pub(crate) struct PathBox {
    pub(crate) path: String,
    /// The file the browser holds in memory for `path`.
    held: Option<Held>,
    choosing: Option<Choosing>,
}

impl PathBox {
    /// Whether a chooser has been opened and has not answered.
    pub(crate) fn choosing(&self) -> bool {
        self.choosing.is_some()
    }

    /// What the box shows: the path, and in the browser the file's name only.
    fn shown(&self) -> String {
        match &self.held {
            Some((_, held)) if held.to_str() == Some(self.path.as_str()) => {
                held.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned())
            }
            _ => self.path.clone(),
        }
    }

    /// Puts `path` in the box, letting go of a file the browser held for another.
    pub(crate) fn set(&mut self, path: String) {
        if self.held.as_ref().is_some_and(|(_, held)| held.to_str() != Some(path.as_str())) {
            self.release();
        }
        self.path = path;
    }

    fn release(&mut self) {
        if let Some((host, path)) = self.held.take() {
            host.release(&path);
        }
    }

    /// Takes the answer of a chooser, when it has come. → whether it changed the path.
    pub(crate) fn poll(&mut self) -> Result<bool, String> {
        let Some((host, rx)) = &self.choosing else { return Ok(false) };
        let chosen = match rx.try_recv() {
            Ok(chosen) => chosen,
            Err(TryRecvError::Empty) => return Ok(false),
            Err(TryRecvError::Disconnected) => {
                self.choosing = None;
                return Err("The file chooser closed.".to_owned());
            }
        };
        let host = host.clone();
        self.choosing = None;
        let Some(path) = chosen else { return Ok(false) };
        let Some(text) = path.to_str().map(str::to_owned) else { return Err("The name of the chosen file is not valid text.".to_owned()) };
        self.release();
        if let Some(host) = host {
            self.held = Some((host, path));
        }
        self.path = text;
        Ok(true)
    }

    /// The label, the box with the arrow of the files used before, and Browse...: `prefix` names the controls in `ui.elements`.
    pub(crate) fn show(&mut self, ui: &mut Ui, t: &Tokens, label: &str, prefix: &str, recent: &[String], seen: &mut Seen) -> Asked {
        let mut asked = Asked::default();
        ui.label(RichText::new(label).font(theme::font(size::LABEL)).color(t.text_dim));
        ui.horizontal(|ui| {
            let typed_by_hand = self.held.is_none();
            let mut text = self.shown();
            let width = (ui.available_width() - 132.0).max(80.0);
            let edit = ui.add(
                TextEdit::singleline(&mut text).interactive(typed_by_hand).desired_width(width).font(theme::font(size::LABEL)).char_limit(PATH_MAX),
            );
            widgets::name_button(&edit, true, label);
            seen.push((format!("{prefix}.file"), edit.rect, true));
            if edit.changed() && typed_by_hand {
                self.set(text);
                asked.changed = true;
            }
            if let Some(path) = recent_list(ui, prefix, recent, seen) {
                self.set(path);
                asked.changed = true;
            }
            let enabled = !self.choosing();
            let browse =
                ui.add_enabled(enabled, egui::Button::new(RichText::new("Browse...").font(theme::font(size::LABEL))).min_size(vec2(76.0, 24.0)));
            seen.push((format!("{prefix}.browse"), browse.rect, enabled));
            asked.browse = browse.clicked();
        });
        asked
    }
}

impl Drop for PathBox {
    fn drop(&mut self) {
        // A chooser that has answered and whose answer nobody took still holds a file.
        if let Some((Some(host), rx)) = &self.choosing
            && let Ok(Some(path)) = rx.try_recv()
        {
            host.release(&path);
        }
        self.release();
    }
}

/// The arrow of a path box: the files imported before, none at first, when the arrow is greyed.
fn recent_list(ui: &mut Ui, prefix: &str, recent: &[String], seen: &mut Seen) -> Option<String> {
    let mut chosen = None;
    let enabled = !recent.is_empty();
    let arrow = ui.add_enabled_ui(enabled, |ui| {
        ComboBox::from_id_salt((prefix, "recent")).width(20.0).selected_text("").show_ui(ui, |ui| {
            for (n, path) in recent.iter().enumerate() {
                let row = ui.selectable_label(false, RichText::new(path).font(theme::font(size::LABEL)));
                seen.push((format!("{prefix}.recent.{n}"), row.rect, true));
                if row.clicked() {
                    chosen = Some(path.clone());
                }
            }
        })
    });
    // The arrow shows no words of its own: this is its name to a screen reader.
    arrow.inner.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, enabled, "Files used before"));
    seen.push((format!("{prefix}.recent"), arrow.inner.response.rect, enabled));
    chosen
}

/// The controls a frame of a dialog drew: name, where, and whether each can be used.
pub(crate) type Seen = Vec<(String, Rect, bool)>;

/// One table of a file as the preview lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Choice {
    pub name: String,
    /// What the person reads: the name, and for a named range the sheet it is on.
    pub label: String,
    /// What `data.import`'s `selection` takes for it.
    pub selection: String,
    /// The worksheet its cells are on.
    pub sheet: String,
    pub worksheet: bool,
}

/// What `data.preview` answered.
#[derive(Clone, Debug, Default)]
pub(crate) struct Preview {
    pub choices: Vec<Choice>,
    pub selection: Option<String>,
    pub delimiter: Option<String>,
    pub encoding: Option<String>,
    pub encoding_label: Option<String>,
    pub headings: Vec<String>,
    /// The first rows, a blank cell as an empty text.
    pub rows: Vec<Vec<String>>,
    pub row_count: usize,
    /// The headings of the key an import would take; empty for the order of the rows.
    pub key: Vec<String>,
    /// The reader's words when it refused the file or the selection.
    pub refusal: Option<String>,
}

fn text_of(value: &Value) -> Option<String> {
    value.as_str().map(str::to_owned)
}

fn texts_of(value: &Value) -> Vec<String> {
    value.as_array().into_iter().flatten().map(|v| v.as_str().unwrap_or_default().to_owned()).collect()
}

fn choice_of(entry: &Value, names: &[&str]) -> Choice {
    let name = entry["name"].as_str().unwrap_or_default().to_owned();
    let sheet = entry["sheet"].as_str().unwrap_or_default().to_owned();
    let worksheet = entry["kind"] == "worksheet";
    // A name a sheet keeps to itself and that another sheet has too is told apart by its sheet.
    let shared = !worksheet && names.iter().filter(|other| other.eq_ignore_ascii_case(&name)).count() > 1;
    let selection = match entry["scope"].as_str() {
        Some(scope) if shared => format!("{scope}!{name}"),
        _ => name.clone(),
    };
    let label = if worksheet { name.clone() } else { format!("{name} (range of {sheet})") };
    Choice { name, label, selection, sheet, worksheet }
}

impl Preview {
    fn of(answer: &Value) -> Preview {
        let entries: Vec<&Value> = answer["choices"].as_array().into_iter().flatten().collect();
        let ranges: Vec<&str> = entries.iter().filter(|e| e["kind"] == "named_range").filter_map(|e| e["name"].as_str()).collect();
        Preview {
            choices: entries.iter().filter(|e| e["kind"] != "text").map(|e| choice_of(e, &ranges)).collect(),
            selection: text_of(&answer["selection"]),
            delimiter: text_of(&answer["delimiter"]),
            encoding: text_of(&answer["encoding"]),
            encoding_label: text_of(&answer["encoding_label"]),
            headings: answer["columns"].as_array().into_iter().flatten().filter_map(|c| text_of(&c["heading"])).collect(),
            rows: answer["rows"].as_array().into_iter().flatten().map(texts_of).collect(),
            row_count: answer["row_count"].as_u64().and_then(|n| usize::try_from(n).ok()).unwrap_or(0),
            key: texts_of(&answer["key"]["columns"]),
            refusal: text_of(&answer["refusal"]),
        }
    }
}

/// The words of a refused command as a person reads them.
pub(crate) fn words(error: &EngineError) -> String {
    match error {
        EngineError::BadParams { msg, .. } | EngineError::Failed { msg, .. } => msg.clone(),
        other => other.to_string(),
    }
}

/// The name of the file at `path` for a sentence.
pub(crate) fn name_of(path: &str) -> String {
    Path::new(path).file_name().map_or_else(|| "the file".to_owned(), |n| n.to_string_lossy().into_owned())
}

/// What the file says to `data.preview` with `params`. An `Err` is words for the person: the file could not be read at all, or what was asked is no table of it.
pub(crate) fn preview(app: &mut DiacraftApp, params: &Value) -> Result<Preview, String> {
    let answer = app.execute("data.preview", params).map_err(|e| words(&e))?;
    let mut preview = Preview::of(&answer);
    if let Some(refusal) = preview.refusal.take() {
        let name = name_of(params["path"].as_str().unwrap_or_default());
        preview.refusal = Some(format!("{name}: {refusal}"));
    }
    Ok(preview)
}

/// What the window keeps of the two dialogs that read a file.
#[derive(Default)]
pub(crate) struct DataUi {
    pub(crate) selector: Option<Box<crate::data_selector::Selector>>,
    pub(crate) quick: Option<Box<crate::quick_import::Quick>>,
    pickers: Option<DataPickers>,
    pub(crate) recent: Recent,
}

impl DataUi {
    /// Whether one of the dialogs is open.
    pub(crate) fn is_open(&self) -> bool {
        self.selector.is_some() || self.quick.is_some()
    }

    /// Closes the dialogs, which were about a drawing that has been replaced. The choosers and the files used before stay.
    pub(crate) fn forget_dialogs(&mut self) {
        self.selector = None;
        self.quick = None;
    }
}

impl DiacraftApp {
    /// Gives the window the native choosers of the files a data set is read from.
    #[must_use]
    pub fn with_data_pickers(mut self, pickers: DataPickers) -> DiacraftApp {
        self.ui.data.pickers = Some(pickers);
        self
    }

    /// `window.quickImport` and `window.dataSelector`: opens the one `id` names, or closes it with `close`.
    pub(crate) fn data_import_command(&mut self, id: &str, close: bool) {
        match (id == "window.quickImport", close) {
            (true, false) => self.open_quick_import(),
            (true, true) => self.close_quick_import(),
            (false, false) => self.open_data_selector(),
            (false, true) => self.close_data_selector(),
        }
    }

    /// Whether the Data Selector or Quick Import waits for a chooser's answer, or Quick Import is at work.
    pub fn importing_data_now(&self) -> bool {
        let data = &self.ui.data;
        data.selector.as_ref().is_some_and(|s| s.choosing()) || data.quick.as_ref().is_some_and(|q| q.working())
    }

    /// Opens the chooser of a file for `wanted`, which answers into `field`: the host's in the browser, else the desktop's on a thread.
    pub(crate) fn browse_data_file(&mut self, ctx: &egui::Context, field: &mut PathBox, wanted: Wanted) -> Result<(), String> {
        if field.choosing() {
            return Ok(());
        }
        if let Some(host) = self.hosting.host.clone() {
            let rx = host.choose(ctx, wanted.want());
            field.choosing = Some((Some(host), rx));
            return Ok(());
        }
        let Some(picker) = self.ui.data.pickers.as_ref().map(|p| p.of(wanted)) else { return Err(NO_CHOOSER.to_owned()) };
        let (tx, rx) = channel();
        let wake = ctx.clone();
        let spawned = std::thread::Builder::new().name("diacraft-data-file".into()).spawn(move || {
            let chosen = guard::catch_panic(|| picker()).ok().flatten();
            // The dialog may have closed meanwhile: there is nobody to answer.
            let _ = tx.send(chosen);
            wake.request_repaint();
        });
        spawned.map_err(|e| format!("The file dialog could not be started: {e}"))?;
        field.choosing = Some((None, rx));
        Ok(())
    }

    /// A file was imported: it is offered again, and on the desktop the list is kept with the settings, unless the browser holds the file.
    pub(crate) fn imported_data_file(&mut self, field: &PathBox) {
        if field.held.is_none() {
            self.ui.data.recent.remember(field.path.trim());
            self.keep_data_files();
        }
    }

    /// Brings up the External Data window after an import, when this build has it.
    pub(crate) fn show_external_data(&mut self) {
        if crate::commands::find_ui_command(SHOW_EXTERNAL_DATA).is_none() {
            return;
        }
        if let Err(error) = self.execute(SHOW_EXTERNAL_DATA, &json!({"shown": true})) {
            self.set_notice(&words(&error));
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_files_name_says_what_it_is() {
        for workbook in ["a.xlsx", "A.XLSM", "old.xls", "b.xlsb", "c.xlw", "/web/3/Plan.Xlsx"] {
            assert_eq!(FileKind::of_path(workbook), FileKind::Workbook, "{workbook}");
        }
        for text in ["a.csv", "a.tsv", "a.txt", "a", "a.xlsx.csv", ""] {
            assert_eq!(FileKind::of_path(text), FileKind::Text, "{text}");
        }
    }

    #[test]
    fn the_files_used_before_are_newest_first_without_repeats_and_capped() {
        let mut recent = Recent::default();
        for n in 0..(MOST_RECENT + 3) {
            recent.remember(&format!("{n}.csv"));
        }
        recent.remember("5.csv");
        let offered = recent.offered(Wanted::Any);
        assert_eq!(offered.len(), MOST_RECENT);
        assert_eq!(offered[0], "5.csv");
        assert_eq!(offered.iter().filter(|p| *p == "5.csv").count(), 1);
        assert!(recent.offered(Wanted::Workbook).is_empty(), "a text file is no workbook");
    }

    #[test]
    fn the_files_a_settings_file_holds_are_brought_to_what_the_window_keeps() {
        let long = "x".repeat(PATH_MAX + 1);
        let exact = "y".repeat(PATH_MAX);
        let mut list: Vec<String> = ["", "  ", " a.csv ", "a.csv", "b\n.csv", long.as_str(), exact.as_str()].map(str::to_owned).to_vec();
        list.extend((0..20).map(|n| format!("n{n}.xlsx")));
        let kept = tidy_files(&list);
        assert_eq!(kept.len(), MOST_RECENT);
        assert_eq!(
            kept[..3],
            ["a.csv".to_owned(), exact, "n0.xlsx".to_owned()],
            "trimmed, once, the newest place, and a path of the most characters stays"
        );
        assert_eq!(Recent::from_stored(&list).paths(), kept);
        assert_eq!(tidy_files(&kept), kept, "a list that was brought in is whole");
        // A file with a very long list costs a bounded look.
        let many: Vec<String> = (0..100_000).map(|n| format!("{n}.csv")).collect();
        assert_eq!(tidy_files(&many).len(), MOST_RECENT);
        assert!(tidy_files(&[]).is_empty());
    }

    #[test]
    fn a_file_with_no_name_is_not_remembered() {
        let mut recent = Recent::default();
        recent.remember("");
        assert!(recent.paths().is_empty());
        recent.remember("a.csv");
        recent.remember("");
        assert_eq!(recent.paths(), ["a.csv"]);
    }

    #[test]
    fn a_name_two_sheets_keep_is_told_apart_by_its_sheet() {
        let answer = json!({"choices": [
            {"kind": "worksheet", "name": "A", "sheet": "A", "scope": null},
            {"kind": "named_range", "name": "Total", "sheet": "A", "scope": "A"},
            {"kind": "named_range", "name": "total", "sheet": "B", "scope": "B"},
            {"kind": "named_range", "name": "Prices", "sheet": "A", "scope": null},
        ]});
        let selections: Vec<String> = Preview::of(&answer).choices.into_iter().map(|c| c.selection).collect();
        assert_eq!(selections, ["A", "A!Total", "B!total", "Prices"]);
    }
}
