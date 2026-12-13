//! Saving from the window: Save and Save As, the unsaved-changes mark in the title, and asking before a change of drawing throws changes away.
//!
//! The commands are the engine's: `file.save` writes the drawing to the file it came from or was last saved to, and `file.save_as {path}`
//! writes it where it is told, taking the kind of file from the extension. A drawing that has no file yet has none to save to, so Save
//! asks for one with the native Save dialog (the app's `SavePicker`, run on a thread of its own as Open's is) and runs `file.save_as`.
//! The engine tracks unsaved edits ([`Session::is_dirty`]): an edit and its undo leave the drawing clean again. In the browser, a save also stays
//! dirty until the file host confirms that it handed over the file. If that fails, the drawing stays open and can be saved again.
//!
//! **Asking.** `file.new` and `file.open` replace the document without asking (they are commands, and a program that runs one never gets a
//! dialog), so the window asks first when the drawing has unsaved changes: New, Open (once a file is chosen) and closing the window. The
//! question has three answers: Save (and then go on, if the save worked), Don't Save, and Cancel. A close asked for by `app.quit` through
//! the control channel is a program's, and is not asked about.
//!
//! **A label being typed is part of the drawing when any of this asks** (of the M3 review): Save, Save As, New, Open and the close
//! send the open text box first (`DiacraftApp::commit_pending_text`), so the question is about the drawing as the person sees it.
//!
//! **The kinds the Save dialog offers** (`save_kinds.rs`): the drawing's own type first (`.diacraft` for a new drawing, the default from 0.2), then the others that the
//! engine says it writes for this drawing, in the design's order. **The dialog keeps the name's extension in step with the kind chosen** (`dialogs.rs`): the name it starts with
//! has the first kind's extension, and choosing another kind gives the name that kind's. A name the dialog still returns with no type (one that does not set it, such as the zenity fallback
//! on Linux) gets the drawing's own type from the window.
//!
//! **Two more questions** (`ask.rs`). A name the Save dialog returned with no file type gets the drawing's own type, and if that file is there the window asks
//! before replacing it (M2). A save onto a file that changed on the disk since the drawing was opened or last saved is refused by the engine
//! (`EngineError::ChangedOnDisk`); the window asks whether to overwrite it (the command is run again with `force`), save as another file, or
//! cancel (M3).
//!
//! **A third**. A Save As the engine refuses because the drawing holds a macro project and the type chosen cannot hold one
//! (`EngineError::MacrosNotAllowed`) is asked about, in the engine's words: "Leave the macros out?" with Save without macros, which runs `file.save_as` again
//! with `drop_macros`, **Save as .vsdm** (or `.vssm`, `.vstm`: the macro-enabled type of the one chosen), which runs `file.save_as` onto that name and keeps the project, and Cancel. The
//! save is still under way while the card is up, so a New, an Open or a close that waits on it waits for the answer.
//!
//! **draw.io diagrams**. A drawing made of a diagram has no file, so Save asks for a name: the diagram type comes first, named
//! `<stem>.drawio` in the folder the diagram came from, and the person may pick another. The window keeps the name of the file it came from and the form it was stored in (the open's answer,
//! [`DiagramOrigin`]): a compressed diagram is saved compressed, and where the window's own name card is used it asks before it saves under that name (`file_host.rs`). After a diagram save
//! the import's card, which says Save asks before it replaces the file, is taken away: Save then writes the drawing's own file. **A drawing opened from a diagram inside an SVG or a
//! PNG** is offered that image first, named `<stem>.drawio.svg` or `.drawio.png`. A dialog that changes only the last part of such a name when the person
//! picks another type gives `flow.drawio.drawio`: the window takes out the part it left ([`mended`]). **One that writes only the last part of the type** (a Mac's panel has no
//! type of two parts) gives `flow.png`: Save As offers no plain picture, so that is saved as `flow.drawio.png` ([`picture_kind`]).
//!
//! **The save note** (`save_note.rs`). A save across the VSDX and OpenDocument formats that carries data the type has no place for, a macro project, objects or signatures is told in
//! a card over the drawing, in the engine's words for the save result's `carried` field, once for the save.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};

use diacraft_engine::file_access::ScopeHandle;
use diacraft_engine::{EngineError, guard, shown};
use egui::Context;
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::ask::{Card, Replacing, SaveAgain, SaveWithout, is_there};
use crate::save_kinds::{
    DRAWIO_EXTENSION, DRAWIO_PNG, DRAWIO_SVG, SavePicker, SaveRequest, extension_of, is_diagram_image, is_drawio, kind_of, macro_twin, save_kinds,
    stem_of,
};
use crate::theme::Tokens;

/// The extension a name chosen without one gets, when the drawing has no file of a type to take it from: a new drawing is a `.diacraft` drawing, DiaCraft's own format and its
/// default from 0.2. A drawing that was opened from a file, or saved to one, is saved as the type it has ([`DiacraftApp::own_extension`]).
pub const DEFAULT_EXTENSION: &str = "diacraft";

/// What the window does once the question about unsaved changes is answered.
#[derive(Clone, Debug, PartialEq)]
pub enum Then {
    /// A new, empty drawing.
    New,
    /// A new drawing made from the built-in template with this id (`file.new {template}`; File > New's tiles), in these units and, where the template has variants and another than its
    /// own drawing was marked, that variant.
    Template(String, diacraft_engine::stencil::Units, Option<String>),
    /// A new drawing made from the sample diagram with this id (`file.new {sample}`; File > New, Sample Diagrams).
    Sample(String),
    /// Finish the active File > New setup with its completed command parameters.
    FinishWizard(std::sync::Arc<Value>),
    /// Open this file.
    Open(PathBuf),
    /// Open this file from a row of the list of recent drawings: a file that is gone is told.
    OpenRecent(PathBuf),
    /// Open a copy of this file: a new drawing with no file (a recent drawing's row).
    OpenCopy(PathBuf),
    /// Close the window.
    Close,
}

/// What the window keeps of the diagram the drawing was made from, until another drawing is shown: the open's answer says it (`file.open`'s `file`), and the engine keeps none of it, since an
/// import is a new drawing with no file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DiagramOrigin {
    /// The name of the file the drawing was opened from, as the person knows it; empty when it is not known.
    pub(crate) name: String,
    /// Whether the file stored its drawing compressed, so that a save of it keeps that form.
    pub(crate) compressed: bool,
    /// The kind of image the diagram was inside, which Save offers first; `None` for a diagram file.
    pub(crate) image: Option<&'static str>,
}

impl DiagramOrigin {
    /// The origin a `file.open` result describes: a diagram opened as a new drawing, or `None` for any other file.
    fn of(result: &Value, from: Option<&Path>) -> Option<DiagramOrigin> {
        let file = result.get("file")?;
        let diagram = file.get("variant").and_then(Value::as_str) == Some(DRAWIO_EXTENSION)
            && file.get("new_from_import").and_then(Value::as_bool) == Some(true);
        let form = file.get("form").and_then(Value::as_str);
        diagram.then(|| DiagramOrigin {
            name: from.and_then(Path::file_name).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            compressed: form == Some("compressed"),
            image: match form {
                Some("svg") => Some(DRAWIO_SVG),
                Some("png") => Some(DRAWIO_PNG),
                _ => None,
            },
        })
    }
}

/// `name` as the name of a diagram: `<stem>.drawio`. A name that ends in `.drawio` stays, one that ends in `.dio` takes `.drawio`, and any other, a dotted stem among them, gets it added.
/// A diagram inside an `image` is `<stem>.drawio.svg` or `<stem>.drawio.png`, the stem without a `.drawio` of its own.
fn diagram_name(name: &str, image: Option<&str>) -> String {
    let path = Path::new(name);
    if let Some(image) = image {
        let stem = match extension_of(name) {
            Some(e) if is_drawio(e) => stem_of(name),
            _ => name,
        };
        return format!("{stem}.{image}");
    }
    match path.extension().and_then(|e| e.to_str()) {
        Some(e) if is_drawio(e) => path.with_extension(DRAWIO_EXTENSION).to_string_lossy().into_owned(),
        _ => format!("{name}.{DRAWIO_EXTENSION}"),
    }
}

/// A Save dialog that changes only the last part of a name gives `flow.drawio.drawio` for `flow.drawio.svg` when the person picks the diagram type (and `flow.drawio.vsdx` for a VSDX
/// one): the part of the image's name it left is taken out. Only for a dialog that was asked with an image's name, only for a type the dialog offers, and never onto a file that is
/// there, which the dialog did not ask about.
fn mended(suggested: &str, chosen: PathBuf) -> PathBuf {
    if !extension_of(suggested).is_some_and(is_diagram_image) {
        return chosen;
    }
    let better = chosen.to_str().and_then(|text| {
        let extension = extension_of(text).filter(|e| kind_of(e).is_some())?;
        let stem = stem_of(text);
        let at = stem.len().checked_sub(".drawio".len())?;
        let stem = stem.get(..at).filter(|_| stem.get(at..).is_some_and(|end| end.eq_ignore_ascii_case(".drawio")))?;
        Some(format!("{stem}.{extension}"))
    });
    match better {
        Some(better) if !is_there(&better) => PathBuf::from(better),
        _ => chosen,
    }
}

/// The diagram picture a name that ends as a plain picture is saved as: `drawio.svg` for `.svg` and `drawio.png` for `.png`, in any case. `None` for any other name, one that ends in
/// `.drawio.svg` or `.drawio.png` among them.
fn picture_kind(name: &str) -> Option<&'static str> {
    let extension = extension_of(name)?;
    [("svg", DRAWIO_SVG), ("png", DRAWIO_PNG)].into_iter().find_map(|(plain, kind)| extension.eq_ignore_ascii_case(plain).then_some(kind))
}

/// The window's part of saving.
#[derive(Default)]
pub(crate) struct Saving {
    picker: Option<SavePicker>,
    /// The Save dialog, running on its thread, and what to do after the save that follows it.
    pick: Option<Receiver<Option<PathBuf>>>,
    /// The name the Save dialog was asked with.
    suggested: String,
    /// The question about unsaved changes on the screen, and what it is about.
    pub(crate) asking: Option<Then>,
    /// What to do when the save that is under way has worked.
    pub(crate) after: Option<Then>,
    /// The engine serialized the current drawing, but the browser failed to hand it over.
    delivery_failed: bool,
    /// The question about a file that is there, when a name the window gave a file type to names one (M2).
    pub(crate) replacing: Option<Replacing>,
    /// The automation roots in force when each card was raised (`diacraft_engine::file_access`), **one for each card**, so that a card raised later (the person's, with no roots) cannot
    /// loosen the roots a request's card is waiting under: a card a request raised is answered under the request's roots, whoever answers it, and one the person raised and the
    /// control channel answers is answered under the roots of the frame that answers it. Taken again when that card is raised again.
    pub(crate) asking_scope: ScopeHandle,
    pub(crate) replacing_scope: ScopeHandle,
    pub(crate) changed_scope: ScopeHandle,
    pub(crate) macros_scope: ScopeHandle,
    /// The question about a file that changed on the disk, and the save to run again if the answer is to overwrite it (M3).
    pub(crate) changed: Option<SaveAgain>,
    /// The question about a macro project the type chosen cannot hold, and the save to run again if the answer is to leave the macros out.
    pub(crate) macros: Option<SaveWithout>,
    /// The window may close: the person said so, or a program did.
    pub(crate) may_close: bool,
    /// The save note of an `.odg` has been shown in this session: it is shown once.
    pub(crate) note_shown: bool,
    /// The save note of the last save, on the screen until it is dismissed, the next save replaces it, or another drawing takes it away.
    pub(crate) note: Option<crate::save_note::SaveNote>,
    /// How many saves have made a note in this session: each note has a number of its own.
    pub(crate) notes_made: u64,
    /// The diagram the drawing was made from, until another drawing is shown.
    pub(crate) diagram: Option<DiagramOrigin>,
}

impl DiacraftApp {
    /// Gives the window a native Save dialog. Without one, a drawing with no file yet cannot be saved from the window.
    pub fn with_save_picker(mut self, picker: SavePicker) -> DiacraftApp {
        self.saving.picker = Some(picker);
        self
    }

    /// Whether the engine has unsaved changes or the browser has not handed over the latest save.
    pub fn is_dirty(&self) -> bool {
        self.session.is_dirty() || self.save_delivery_pending() || self.saving.delivery_failed
    }

    /// Whether the question about unsaved changes is on the screen.
    pub fn prompt_open(&self) -> bool {
        self.saving.asking.is_some()
    }

    /// Whether the Save dialog is open.
    pub fn save_dialog_open(&self) -> bool {
        self.saving.pick.is_some()
    }

    /// Whether Save can be used now: a drawing is open and the engine has the commands.
    pub fn can_save(&self) -> bool {
        // A drawing with a file is saved in place with no dialog; one with none needs the Save dialog, which waits for any other file dialog (`file_dialog.rs`).
        self.command_enabled("file.save").is_ok()
            && !self.save_dialog_open()
            && !self.save_delivery_pending()
            && (self.session.path().is_some() || self.file_dialog().is_none())
    }

    /// Whether Save As can be used now: as [`DiacraftApp::can_save`], and the app has a dialog to ask for the name.
    pub fn can_save_as(&self) -> bool {
        self.command_enabled("file.save_as").is_ok()
            && (self.saving.picker.is_some() || self.has_file_host())
            && !self.save_dialog_open()
            && !self.save_delivery_pending()
            && !self.name_card_for(crate::file_host::Purpose::Save)
            && self.file_dialog().is_none()
    }

    /// Save: writes the drawing to its file, or asks for one if it has none (Ctrl+S, the Quick Access Toolbar, the File view).
    pub fn save(&mut self, ctx: &Context) {
        self.commit_pending_text();
        if !self.can_save() {
            return;
        }
        if self.session.path().is_some() {
            self.save_in_place(ctx, false);
        } else {
            self.save_as(ctx);
        }
    }

    /// Save As: asks for a file with the dialog and writes the drawing there (Ctrl+Shift+S).
    pub fn save_as(&mut self, ctx: &Context) {
        self.commit_pending_text();
        // (A drawing that came from a flat `.fodg` is saved as any drawing is, made `file.save_as` usable for it, so nothing here is its own.)
        if self.command_enabled("file.save_as").is_err()
            || self.save_dialog_open()
            || self.save_delivery_pending()
            || self.name_card_for(crate::file_host::Purpose::Save)
        {
            return;
        }
        // One file dialog at a time (`file_dialog.rs`).
        if self.refuse_while_a_file_dialog_is_open() {
            return;
        }
        // With a host (the browser) the page names the file, or the window's own card does (`file_host.rs`).
        if self.has_file_host() {
            let request = self.save_request();
            self.saving.suggested.clone_from(&request.name);
            if let Some(rx) = self.ask_for_name(ctx, crate::file_host::Purpose::Save, request) {
                self.saving.pick = Some(rx);
            }
            return;
        }
        let Some(picker) = self.saving.picker.clone() else {
            self.set_notice("Saving to a new file needs a file dialog, which this build does not have.");
            return;
        };
        let request = self.save_request();
        self.saving.suggested.clone_from(&request.name);
        let (tx, rx) = channel();
        let wake = ctx.clone();
        let spawned = std::thread::Builder::new().name("diacraft-save-dialog".into()).spawn(move || {
            // A dialog that panics is no file chosen.
            let chosen = guard::catch_panic(|| picker(request)).ok().flatten();
            let _ = tx.send(chosen);
            wake.request_repaint();
        });
        match spawned {
            Ok(_) => self.saving.pick = Some(rx),
            Err(e) => self.set_notice(&format!("The file dialog could not be started: {e}")),
        }
    }

    /// A file was opened (`file_open.rs`): the diagram it came from, or none for any other file. It comes after `drawing_replaced`, which forgets the last.
    pub(crate) fn set_diagram_origin(&mut self, result: &Value, from: Option<&Path>) {
        self.saving.diagram = DiagramOrigin::of(result, from);
    }

    /// Whether the drawing was made from a diagram and has no file yet: its Save offers the diagram type first.
    fn is_unsaved_diagram(&self) -> bool {
        self.saving.diagram.is_some() && self.session.path().is_none()
    }

    /// Whether `name` is the name of the diagram this drawing came from (in any case: a file system may not tell the cases apart).
    pub(crate) fn names_the_opened_diagram(&self, name: &str) -> bool {
        self.saving.diagram.as_ref().is_some_and(|d| !d.name.is_empty() && d.name.to_lowercase() == name.to_lowercase())
    }

    /// The extension of the type the drawing is saved as: **the type it was read as, or last saved as** (what the package is, which the engine sniffed), and not what the
    /// file is called, which may be anything (an `.odg` called `a.vsdx`, a VSDX file called `v.odg`: the engine refuses to save either as the type its name says). A drawing
    /// with no file of a type (a new one, and one made from a template: the bytes it has are the template's, and are no file) is saved as [`DEFAULT_EXTENSION`], `.diacraft`. A drawing made of
    /// a diagram that has no file yet is saved as a diagram, and a `.dio` file as `.drawio`, the one name the dialog offers.
    fn own_extension(&self) -> &'static str {
        match self.session.source().filter(|f| f.format().is_some()).and_then(|f| f.extension()) {
            Some(extension) if is_drawio(extension) => DRAWIO_EXTENSION,
            Some(extension) => extension,
            None if self.is_unsaved_diagram() => self.saving.diagram.as_ref().and_then(|d| d.image).unwrap_or(DRAWIO_EXTENSION),
            None => DEFAULT_EXTENSION,
        }
    }

    /// What the Save dialog is asked: [the name it starts with](DiacraftApp::suggested_file_name), and the kinds of file it offers, **the drawing's own first**: the dialog
    /// selects its first kind. Which kinds are offered is the engine's answer (`Session::save_as_allows`, [`save_kinds`]), and their order the design's.
    pub(crate) fn save_request(&self) -> SaveRequest {
        let stencil = self.session.source().is_some_and(|f| f.is_stencil());
        SaveRequest {
            name: self.suggested_file_name(),
            kinds: save_kinds(self.own_extension(), stencil, |extension| self.session.save_as_allows(extension)),
            // The drawing made of a draw.io diagram has no file: its dialog starts in the folder the diagram came from (`open_note.rs`).
            directory: self.import_folder(),
        }
    }

    /// The name the Save dialog starts with: the drawing's own file name **with the extension of the type it is saved as** (`a.vsdx` of an `.odg` is `a.odg`), or, for a
    /// drawing with no file, its name with `.diacraft` when it has no extension.
    pub(crate) fn suggested_file_name(&self) -> String {
        let name = self.display_name();
        // The title of a drawing made of a diagram is the file's stem, which may hold a dot of its own (`plan.v2`).
        if self.is_unsaved_diagram() {
            return diagram_name(&name, self.saving.diagram.as_ref().and_then(|d| d.image));
        }
        let has_file = self.session.source().is_some_and(|f| f.is_named());
        let own = self.own_extension();
        let path = std::path::Path::new(&name);
        if has_file && !name.is_empty() {
            return format!("{}.{own}", stem_of(&name));
        }
        if path.extension().is_some() { name } else { format!("{name}.{own}") }
    }

    /// `file.save`, with `force` when the person has said to overwrite a file that changed on the disk. A file that changed is asked about.
    pub(crate) fn save_in_place(&mut self, ctx: &Context, force: bool) {
        let params = if force { json!({ "force": true }) } else { json!({}) };
        match self.execute("file.save", &params) {
            Ok(done) => self.after_save(ctx, &done),
            Err(EngineError::ChangedOnDisk { .. }) => self.ask_changed(ctx, SaveAgain::InPlace),
            Err(e) => self.save_failed(&e),
        }
    }

    /// Writes the drawing to the file the Save dialog returned. **A name with no file type gets the drawing's own type here** (`.diacraft` for a new drawing, `.vsdx` for one
    /// opened from a VSDX file, `.odg` for a drawing that came from an `.odg`): the fallback for a dialog that did not set the extension of the kind chosen (see the module
    /// docs). **A name that ends in `.svg` or `.png` alone is the diagram inside that picture**: Save As offers no plain picture, so such a name is
    /// `<stem>.drawio.svg` or `<stem>.drawio.png`, for a drawing that is offered that type (a stencil is not, and the engine says what it writes). Both changes come after the
    /// dialog's own check of the name it was given, so when the file of the changed name is there the person is asked before it is replaced (M2).
    pub(crate) fn save_to(&mut self, ctx: &Context, path: PathBuf) {
        let Some(text) = path.to_str() else {
            self.opening.banner = Some("That file name is not text DiaCraft can use, so the drawing was not saved.".to_owned());
            self.saving.after = None;
            return;
        };
        let picture = picture_kind(text).filter(|kind| self.save_request().kinds.iter().any(|offered| offered.extension == *kind));
        // The name the drawing is written under, and whether it is another than the one the dialog gave.
        let (text, changed) = match picture {
            Some(kind) => (format!("{}.{kind}", stem_of(text)), true),
            None if path.extension().is_none() => (format!("{text}.{}", self.own_extension()), true),
            None => (text.to_owned(), false),
        };
        if changed && is_there(&text) {
            self.saving.replacing = Some(if picture.is_some() { Replacing::Picture(text) } else { Replacing::Save(text) });
            self.saving.replacing_scope = ScopeHandle::capture();
            ctx.request_repaint();
            return;
        }
        self.save_text_to(ctx, &text, false);
    }

    /// `file.save_as` to `text`, with `force` when the person has said to overwrite the drawing's own file that changed on the disk.
    pub(crate) fn save_text_to(&mut self, ctx: &Context, text: &str, force: bool) {
        self.save_text_with(ctx, text, force, false);
    }

    /// `file.save_as` to `text`, with `force` when the person has said to overwrite the drawing's own file that changed on the disk, and with
    /// `drop_macros` when the person has said to leave the macro project out. **A save the engine refuses for the macros is asked about, once**: the card
    /// ([`SaveWithout`]) keeps the name and `force`, and the save runs again with `drop_macros`; a refusal that comes after the person said to leave them
    /// out is a failure like another, told in the banner. The save is still under way while the card is up, so what waits on it (`saving.after`) is kept.
    pub(crate) fn save_text_with(&mut self, ctx: &Context, text: &str, force: bool, drop_macros: bool) {
        let mut params = serde_json::Map::new();
        params.insert("path".to_owned(), json!(text));
        if force {
            params.insert("force".to_owned(), json!(true));
        }
        if drop_macros {
            params.insert("drop_macros".to_owned(), json!(true));
        }
        // A diagram that came compressed is saved compressed, inside a picture or not.
        let diagram = extension_of(text).is_some_and(|e| is_drawio(e) || is_diagram_image(e));
        if diagram && self.saving.diagram.as_ref().is_some_and(|d| d.compressed) {
            params.insert("compressed".to_owned(), json!(true));
        }
        match self.execute("file.save_as", &Value::Object(params)) {
            Ok(done) => self.after_save(ctx, &done),
            Err(EngineError::ChangedOnDisk { .. }) => self.ask_changed(ctx, SaveAgain::As { path: text.to_owned(), drop_macros }),
            Err(EngineError::MacrosNotAllowed { msg, .. }) if !drop_macros => {
                let keep_as = self.macro_enabled_name(text);
                self.saving.macros = Some(SaveWithout { path: text.to_owned(), force, words: sentence(&shown(&msg, WORDS_SHOWN)), keep_as });
                self.saving.macros_scope = ScopeHandle::capture();
                ctx.request_repaint();
            }
            Err(e) => self.save_failed(&e),
        }
    }

    /// The name the drawing is saved under to keep its macro project, when the type of `text` cannot hold one: the same name with the macro-enabled type of it (`.vsdx` is `.vsdm`, `.vssx`
    /// `.vssm`, `.vstx` `.vstm`), and the type. `None` when the type has no such twin, or the engine does not write the twin for this drawing (`Session::save_as_allows`).
    pub(crate) fn macro_enabled_name(&self, text: &str) -> Option<(String, &'static str)> {
        let twin = macro_twin(extension_of(text)?)?;
        if !self.session.save_as_allows(twin) {
            return None;
        }
        Some((format!("{}.{twin}", stem_of(text)), twin))
    }

    /// The answer to the macros card to keep the project: `file.save_as` onto `path`, the macro-enabled name, with no `drop_macros`. **A file that is there is asked about first**
    /// (the dialog asked about the name it gave, and not this one), unless it is the drawing's own file, which a Save would replace as well. The save is still under way while it is
    /// asked, so what waits on it (`saving.after`) is kept.
    pub(crate) fn save_macro_enabled(&mut self, ctx: &Context, path: &str, force: bool) {
        let own = self.session.path().is_some_and(|own| own == std::path::Path::new(path));
        if is_there(path) && !own {
            self.saving.replacing = Some(Replacing::Macros(path.to_owned()));
            self.saving.replacing_scope = ScopeHandle::capture();
            ctx.request_repaint();
        } else {
            self.save_text_with(ctx, path, force, false);
        }
    }

    /// The file changed on the disk: asks what to do, and keeps what to do afterwards (`saving.after`) until it is answered.
    fn ask_changed(&mut self, ctx: &Context, again: SaveAgain) {
        self.saving.changed = Some(again);
        self.saving.changed_scope = ScopeHandle::capture();
        ctx.request_repaint();
    }

    /// Whether the Save dialog the question about a changed file offers can be shown: the app has one.
    pub(crate) fn can_save_as_now(&self) -> bool {
        (self.saving.picker.is_some() || self.has_file_host()) && self.command_enabled("file.save_as").is_ok()
    }

    /// A save worked: say so, and go on with what the question was about.
    fn after_save(&mut self, ctx: &Context, done: &Value) {
        #[cfg(not(target_arch = "wasm32"))]
        if !self.session().is_dirty() {
            self.retire_recovery();
        }
        let notes = done.get("warning_count").and_then(Value::as_u64).unwrap_or(0);
        if notes > 0 {
            log::warn!("saving {} gave {notes} notes", self.display_name());
        }
        let name = self.display_name();
        // What the save says of what it did not write is in the status bar, the first note in its words and the number of the rest, and all of them in the log.
        let first = done.get("warnings").and_then(Value::as_array).and_then(|w| w.first()).and_then(Value::as_str);
        let suffix = match (notes, first) {
            (0, _) => String::new(),
            (1, Some(first)) => format!(" {}", sentence(first)),
            (n, Some(first)) => format!(" {} ({} more notes about the file are in the log.)", sentence(first), n - 1),
            (n, None) => format!(" ({n} notes about the file are in the log.)"),
        };
        let head = format!("Saved {name}.");
        let path = self.session.path().map(Path::to_path_buf);
        // A save by the person moves the drawing to the top of the list of recent drawings, and Save As puts the new file there.
        if let Some(path) = path.as_deref() {
            self.record_recent(path);
        }
        self.opening.banner = None;
        // What the file carries (the design's 5.6): the note of this save, in the engine's words for the result's `carried` field; for a diagram, for its `written` field.
        self.set_save_note(done);
        // The card of an import says Save asks before it replaces the file it came from, which is past once the drawing has been saved as a diagram: Save then writes its own file.
        if done.get("written").is_some() {
            self.dismiss_import_note();
        }
        // The save note of an `.odg` (design decision 8): what a LibreOffice save would drop of the drawing, said once in a session in the banner, which a person
        // dismisses. A program is told in every result (`notes`).
        if !self.saving.note_shown
            && let Some(words) =
                done.get("notes").and_then(Value::as_array).and_then(|n| n.first()).and_then(|n| n.get("words")).and_then(Value::as_str)
        {
            self.opening.banner = Some(words.to_owned());
            self.saving.note_shown = true;
        }
        // Browser serialization alone is not a save to a file. Wait for the host's delivery before continuing with New, Open or Close.
        if self.has_file_host() {
            let Some(path) = path else {
                self.finish_browser_save(ctx, Some("there was no file to hand over"));
                return;
            };
            self.set_drawing_notice(&format!("Saving {name}…"));
            self.hand_over_save(ctx, &path, &head, suffix.trim());
            return;
        }
        self.set_drawing_notice(&format!("{head}{suffix}"));
        if let Some(then) = self.saving.after.take() {
            self.proceed(ctx, then);
        }
    }

    pub(crate) fn finish_browser_save(&mut self, ctx: &Context, failure: Option<&str>) {
        self.saving.delivery_failed = failure.is_some();
        if let Some(why) = failure {
            // The card says what the file carries, and there is no file.
            self.saving.note = None;
            self.set_drawing_notice("The drawing was not saved to a file.");
            self.tell_save_failure(format!("The file could not be handed over. {} Your drawing is still open; save it again.", sentence(why)));
        } else if let Some(then) = self.saving.after.take() {
            // Edits can still arrive while the browser is writing or starting a download.
            self.ask_then(ctx, then);
        }
    }

    /// Lets go of what waited on a save that did not happen, and says why it did not: in the New drawing's setup when that is what waited, which covers the banner, and else in the banner.
    fn tell_save_failure(&mut self, message: String) {
        let in_setup = matches!(self.saving.after, Some(Then::FinishWizard(_)));
        self.discard_save_followup();
        match &mut self.ui.new_page.wizard {
            Some(setup) if in_setup => setup.error = Some(message),
            _ => self.opening.banner = Some(message),
        }
    }

    fn discard_save_followup(&mut self) {
        if let Some(Then::Open(path)) = self.saving.after.take() {
            // The browser staged these bytes for opening the drawing that was waiting on this save.
            self.release_file(&path);
        }
    }

    /// The drawing was replaced (`file.new`, an opened file: by the person or by a program on the control channel): a question about saving the drawing that
    /// is gone is closed, and what waited on that save is let go. Left up, Save without, Overwrite or Replace would write the new drawing, under words
    /// about the old one's macro project or file, and then do the New, the Open or the close that was waiting. The questions about an export and about
    /// unsaved changes are not about a save of the drawing, and stay.
    pub(crate) fn forget_save_questions(&mut self) {
        self.forget_save_delivery();
        self.saving.delivery_failed = false;
        self.saving.macros = None;
        self.saving.changed = None;
        if matches!(self.saving.replacing, Some(Replacing::Save(_) | Replacing::Picture(_) | Replacing::Macros(_) | Replacing::Opened { .. })) {
            self.saving.replacing = None;
        }
        // The diagram the drawing that is gone came from (`set_diagram_origin` follows for one that is opened).
        self.saving.diagram = None;
        self.discard_save_followup();
        // The note is about the file the drawing that is gone was saved to.
        self.saving.note = None;
    }

    fn save_failed(&mut self, error: &EngineError) {
        self.tell_save_failure(save_failure_text(&self.display_name(), error));
    }

    /// Takes the Save dialog's answer when it comes. Runs before every frame.
    pub(crate) fn advance_save(&mut self, ctx: &Context) {
        self.watch_close(ctx);
        let Some(rx) = &self.saving.pick else { return };
        match rx.try_recv() {
            Ok(Some(path)) => {
                self.saving.pick = None;
                let path = mended(&self.saving.suggested, path);
                self.save_to(ctx, path);
            }
            Ok(None) | Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.saving.pick = None;
                self.saving.after = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => ctx.request_repaint_after(std::time::Duration::from_millis(250)),
        }
    }

    /// Asks before the window closes with unsaved changes. A close a program asked for (`app.quit`) is not asked about.
    ///
    /// **A label being typed is sent first** (M1): a close from the desktop's frame or Alt+F4 finds the drawing changed, and asks. **A close while
    /// another question is on the screen is held back** (the person answers that one), and not asked about on top of it: any card of the saving flow
    /// ([`DiacraftApp::a_card_waits`]), the question about unsaved changes too, since a card keeps the place, and the roots, it was raised with (a close
    /// card that took its place would take the roots of the frame the person closed in).
    pub(crate) fn watch_close(&mut self, ctx: &Context) {
        let close_asked = ctx.input(|i| i.viewport().close_requested());
        if !close_asked || self.saving.may_close || self.quit_requested() {
            return;
        }
        self.commit_pending_text();
        if self.is_dirty() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            if !self.a_card_waits() && !self.save_delivery_pending() {
                self.saving.asking = Some(Then::Close);
                self.saving.asking_scope = ScopeHandle::capture();
            }
        }
    }

    /// Does `then`, after asking first if the drawing has unsaved changes. A label being typed is sent first, so it counts (M1). **While a card is waiting for its answer
    /// another is not raised over it** (as `watch_close` does not): the card on the screen is answered first, and what was asked now is said not to have been done, so that a
    /// card a request raised keeps the place, and the roots, it was raised with.
    pub fn ask_then(&mut self, ctx: &Context, then: Then) {
        if self.save_delivery_pending() {
            if let Then::Open(path) = then {
                self.release_file(&path);
            }
            self.set_notice("The browser is still saving this drawing. Wait for the save to finish, and then ask again.");
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if matches!(then, Then::Open(_)) {
            self.finish_pane_edits_for_open(ctx);
        }
        self.commit_pending_text();
        if self.is_dirty() {
            if self.a_card_waits() {
                self.set_notice("A question is waiting for its answer: answer it first, and then ask again.");
                return;
            }
            self.saving.asking = Some(then);
            self.saving.asking_scope = ScopeHandle::capture();
            ctx.request_repaint();
        } else {
            self.proceed(ctx, then);
        }
    }

    /// Whether a card of the saving flow is on the screen: unsaved changes, a file to replace, a file that changed, or macros to leave out.
    fn a_card_waits(&self) -> bool {
        self.saving.asking.is_some() || self.saving.replacing.is_some() || self.saving.changed.is_some() || self.saving.macros.is_some()
    }

    fn proceed(&mut self, ctx: &Context, then: Then) {
        match then {
            Then::New => match self.execute("file.new", &json!({})) {
                Ok(_) => self.ui.backstage = None,
                Err(e) => self.set_notice(&e.to_string()),
            },
            Then::Template(id, units, variant) => {
                let mut params = json!({"template": id,"units":units.word()});
                if let (Some(variant), Some(map)) = (variant, params.as_object_mut()) {
                    map.insert("variant".to_owned(), Value::String(variant));
                }
                // In the browser, a template whose stencils' files are not all here waits for them first, with a card and Cancel, over the File view (`stencil_wait.rs`).
                if self.wait_for_template(&params) {
                    return;
                }
                match self.execute("file.new", &params) {
                    Ok(_) => self.ui.backstage = None,
                    Err(e) => self.set_notice(&e.to_string()),
                }
            }
            Then::Sample(id) => match self.execute("file.new", &json!({"sample": id})) {
                Ok(_) => self.ui.backstage = None,
                Err(e) => self.set_notice(&e.to_string()),
            },
            Then::FinishWizard(params) => self.finish_wizard(ctx, params),
            Then::Open(path) => self.open_path(ctx, path),
            Then::OpenRecent(path) => self.open_path_as(ctx, path, crate::file_open::Origin::Recent),
            Then::OpenCopy(path) => self.open_copy_now(ctx, path),
            Then::Close => {
                self.saving.may_close = true;
                // In a browser the window is not closed by a viewport command (the web runner has none for it): the page is asked, and says when the browser keeps the window.
                if !self.close_in_browser() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }
    }

    /// The answer to the question: Save, and then go on if it worked.
    fn answer_save(&mut self, ctx: &Context) {
        let Some(then) = self.saving.asking.take() else { return };
        self.saving.after = Some(then);
        if self.session.path().is_some() {
            self.save_in_place(ctx, false);
        } else {
            self.save_as(ctx);
            // No dialog could be opened: nothing will come back, and nothing is waiting. (The window's own card for a name is a dialog that answers itself.)
            if !self.save_dialog_open() && !self.name_card_for(crate::file_host::Purpose::Save) {
                self.saving.after = None;
            }
        }
    }

    /// The question about unsaved changes, over the window: three buttons, and a shade behind it that nothing under takes the pointer through.
    pub(crate) fn save_prompt(&mut self, ctx: &Context, t: Tokens) {
        let Some(then) = self.saving.asking.clone() else { return };
        let name = self.display_name();
        let words = match then {
            Then::New | Then::Template(..) | Then::Sample(_) | Then::FinishWizard(_) => "A new drawing replaces this one.",
            Then::Open(_) | Then::OpenRecent(_) => "The file you chose replaces this drawing.",
            Then::OpenCopy(_) => "A copy of the file you chose replaces this drawing.",
            Then::Close => "DiaCraft is closing.",
        };
        let heading = format!("Do you want to save changes to {name}?");
        let detail = format!("{words} Changes that are not saved will be lost.");
        let card = Card {
            id: "card_unsaved",
            heading: &heading,
            detail: &detail,
            buttons: &[("Save", "prompt.save", true), ("Don't Save", "prompt.dont_save", true), ("Cancel", "prompt.cancel", true)],
            cancel: 2,
        };
        match self.show_card(ctx, t, &card) {
            Some(0) => self.answer_save(ctx),
            Some(1) => {
                if let Some(then) = self.saving.asking.take() {
                    self.proceed(ctx, then);
                }
            }
            Some(_) => self.saving.asking = None,
            None => {}
        }
    }
}

/// The most characters of the engine's refusal the card about the macros shows: the whole of its words, which end with the way out.
const WORDS_SHOWN: usize = 700;

/// The engine's words as a sentence: a capital letter first and a full stop at the end.
fn sentence(msg: &str) -> String {
    let mut chars = msg.trim().chars();
    let text = chars.next().map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect());
    if text.ends_with('.') { text } else { format!("{text}.") }
}

/// What a person is told when a save did not work: the engine's own words (they hold no path and no class), as a sentence.
pub fn save_failure_text(name: &str, error: &EngineError) -> String {
    match error {
        EngineError::Failed { msg, .. }
        | EngineError::BadParams { msg, .. }
        | EngineError::StencilUnavailable { msg, .. }
        | EngineError::NotLoaded { msg, .. } => {
            format!("{name} was not saved. {} The drawing is as it was, and the file on the disk was not changed.", sentence(&shown(msg, 300)))
        }
        EngineError::Internal { .. } => {
            format!("DiaCraft met an internal problem while saving {name}, so it was not saved. The drawing is as it was. Please report this bug.")
        }
        other => format!("{name} was not saved: {}.", shown(&other.to_string(), 300)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_is_told_as_a_sentence_that_says_nothing_was_changed() {
        let link = EngineError::Failed {
            cmd: "file.save_as".into(),
            msg: "the drawing could not be saved: a link stands where the file should be, and it does not lead to this drawing's own file; name the file itself"
                .into(),
        };
        let text = save_failure_text("plan.vsdx", &link);
        assert!(text.starts_with("plan.vsdx was not saved. The drawing could not be saved: a link stands"), "{text}");
        assert!(text.contains("name the file itself.") && text.contains("not changed"), "{text}");
        assert!(!text.contains("file.save_as") && !text.contains('`'), "no command id: {text}");
    }

    /// The engine's words, as the card and the status bar show them: a capital letter first, a full stop at the end and not twice, the ends trimmed.
    #[test]
    fn the_engines_words_become_a_sentence() {
        assert_eq!(sentence("the drawing could not be saved: no room"), "The drawing could not be saved: no room.");
        assert_eq!(sentence("  already said.  "), "Already said.");
        assert_eq!(sentence("a part (/x/y.bin)"), "A part (/x/y.bin).");
        assert_eq!(sentence("éclair"), "Éclair.");
    }

    #[test]
    fn a_bug_is_told_without_its_details() {
        let text = save_failure_text("a.vsdx", &EngineError::Internal { cmd: "file.save".into(), msg: "index out of bounds: secret".into() });
        assert!(text.contains("internal problem") && !text.contains("secret"), "{text}");
    }

    /// A card is not raised over another: the one on the screen keeps its place (and the roots it was raised under), and what was asked is said not to have been done.
    #[test]
    fn a_question_is_not_raised_over_another() {
        let ctx = Context::default();
        let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None);
        app.execute("file.new", &json!({})).expect("a drawing");
        app.execute("page.add", &json!({})).expect("an edit, so that the drawing has unsaved changes");
        assert!(app.is_dirty());
        // With no card up, it asks.
        app.ask_then(&ctx, Then::New);
        assert_eq!(app.saving.asking, Some(Then::New));
        app.saving.asking = None;
        // With a card of any of the four up, it asks nothing and says so.
        for raise in [
            |s: &mut Saving| s.changed = Some(SaveAgain::InPlace),
            |s: &mut Saving| s.replacing = Some(Replacing::Save("a.vsdx".to_owned())),
            |s: &mut Saving| s.asking = Some(Then::Close),
        ] {
            let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None);
            app.execute("file.new", &json!({})).expect("a drawing");
            app.execute("page.add", &json!({})).expect("an edit");
            raise(&mut app.saving);
            let before = (app.saving.asking.clone(), app.saving.replacing.clone(), app.saving.changed.clone());
            app.ask_then(&ctx, Then::New);
            assert_eq!(
                (app.saving.asking.clone(), app.saving.replacing.clone(), app.saving.changed.clone()),
                before,
                "the card that was up is as it was"
            );
            assert!(app.notice().is_some_and(|n| n.contains("waiting for its answer")), "{:?}", app.notice());
        }
    }

    /// The window runs `watch_close` for a close the desktop asked for, in a frame of its own.
    fn close_asked(app: &mut DiacraftApp, ctx: &Context) {
        let mut input = egui::RawInput::default();
        input.viewports.entry(egui::ViewportId::ROOT).or_default().events.push(egui::ViewportEvent::Close);
        let mut output = ctx.run_ui(input, |ui| app.watch_close(ui.ctx()));
        // (The pass's texture changes are not applied by anything here: dropping them unhandled is a panic of epaint's.)
        output.textures_delta.clear();
    }

    /// A close the desktop asks for is held back while any card of the saving flow is on the screen, the one about unsaved changes too (as `ask_then` holds back what it is asked): the
    /// card that was raised first keeps its place, what it was raised for and **the roots it was raised under** (a request's New, answered under the request's roots), and is not
    /// replaced by a close card that takes the roots of the frame the person closed in.
    #[test]
    fn a_close_is_not_raised_over_the_question_about_unsaved_changes_and_keeps_the_roots_it_was_raised_under() {
        use diacraft_engine::file_access::{AutomationRoots, confine, current};
        let dir = std::env::temp_dir().join(format!("diacraft-save-close-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a folder for the root");
        let roots = AutomationRoots::new(&[], &[dir.as_path()]).expect("a root").expect("roots");
        let ctx = Context::default();
        let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None);
        app.execute("file.new", &json!({})).expect("a drawing");
        app.execute("page.add", &json!({})).expect("an edit, so that the drawing has unsaved changes");
        // A request asks (File > New, by a key it sent), under its roots.
        confine(Some(&roots), || app.ask_then(&ctx, Then::New));
        let under_roots = |app: &DiacraftApp| app.saving.asking_scope.clone().run(|| current().is_some());
        assert_eq!(app.saving.asking, Some(Then::New));
        assert!(under_roots(&app), "the question was raised under the request's roots");
        // The person closes the window, in a frame that has no roots.
        close_asked(&mut app, &ctx);
        assert_eq!(app.saving.asking, Some(Then::New), "the question on the screen is answered first, and not replaced by the close");
        assert!(under_roots(&app), "and it keeps the roots it was raised under");
        assert!(!app.saving.may_close, "and nothing closed");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The cards that already held a close back still do, and a close with no card up asks, with the roots of the frame it came in.
    #[test]
    fn a_close_with_no_card_up_asks_and_one_with_a_card_up_does_not() {
        let ctx = Context::default();
        let dirty = || {
            let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None);
            app.execute("file.new", &json!({})).expect("a drawing");
            app.execute("page.add", &json!({})).expect("an edit");
            app
        };
        let mut app = dirty();
        close_asked(&mut app, &ctx);
        assert_eq!(app.saving.asking, Some(Then::Close), "no card was up: the close asks");
        for raise in
            [|s: &mut Saving| s.changed = Some(SaveAgain::InPlace), |s: &mut Saving| s.replacing = Some(Replacing::Save("a.vsdx".to_owned()))]
        {
            let mut app = dirty();
            raise(&mut app.saving);
            close_asked(&mut app, &ctx);
            assert_eq!(app.saving.asking, None, "a card was up: the close is held back");
        }
        let mut clean = DiacraftApp::new(diacraft_engine::Session::new(), None);
        clean.execute("file.new", &json!({})).expect("a drawing");
        close_asked(&mut clean, &ctx);
        assert_eq!(clean.saving.asking, None, "nothing to save: nothing is asked");
    }
}
