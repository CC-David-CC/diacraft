//! Printing from the window: the Print view of the File view, its settings, and the job that sends a drawing to a printer or to a PDF.
//!
//! **What the window does and what it asks.** The window plans what a print puts on paper (`diacraft_engine::print`, from the page's own cells), shows
//! it in the preview (`print_preview.rs`, `print_view.rs`), and when the person presses Print it **makes the PDF a printer is given** (`print::pdf`:
//! a page for each sheet, at the paper's size) and hands it to a [`PrintService`]. The service is the desktop app's: it is the one that knows the
//! system's spooler (`apps/diacraft/src/printing.rs`, over `craft-print`), as the Open dialog is the app's. A window with no service has no
//! printer, and its Print view offers the PDF alone, as the web does.
//!
//! **Off the window's thread.** Everything slow is done on a thread of its own and never waits on a frame: listing the printers (the spooler may be
//! slow to answer), choosing the file of a PDF, drawing the pages and sending the job. The window asks for a frame when each answers. A job in
//! progress can be cancelled until it reaches the spooler ([`PrintCancel`]).
//!
//! **Destinations.** A printer of the service's list, or **Save as PDF**, which writes what a printer would be given to a file, through the engine's
//! `file.print` (so its path has an export's rules: the drawing's own file is never written, a link is refused). A drawing whose sheets take
//! different papers is sent as one job to the printer for each run of sheets that share a paper, in order (a printer takes one paper to a job).
//!
//! **Settings** are the window's, not the drawing's (a setting of the print is not saved with it): the printer, copies, whether copies are collated,
//! two-sided printing, colour or black and white, and what to print. Paper, orientation, margins and scale are the **page's own** (`PaperKind`,
//! `PrintPageOrientation` and the rest, `diacraft_render::print`), changed by Page Setup and not here.
//!
//! **What to print** is the census's **Print What**: Print All Pages, Print Current Page,
//! Current View (the part of the page on view that the drawing area shows), Print Selection (the shapes selected on the page on view, quiet with
//! nothing selected) and Custom Print (the pages from Pages to to, two spinners at 1 that choose Custom Print when either changes). The window
//! turns the choice into the engine's `print::Pages` with its page, its view and its selection ([`DiacraftApp::print_pages`]); the engine plans it.
//!
//! **Black and white** is the preview's, the PDF's and the spooler's alike: the preview draws the sheet in greys as soon as it is chosen,
//! the PDF given to a printer or saved as a file has every colour as its grey (`PrintColor::Grayscale`, BT.601's weights), and the
//! job also asks the spooler for monochrome. It is chosen for Save as PDF as for a printer.
//!
//! The commands are `window.backstage` with page `Print` (the view), `print.set` (the settings and the sheet on view) and `print.start` (Print),
//! and the engine's `file.print_preview` and `file.print`.

mod header_footer;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::sync::{Arc, Mutex};

use diacraft_engine::doc::Document;
use diacraft_engine::print::{
    JobPlan, Pages, PrintColor, PrintError, PrintOptions, PrintOrigin, TextMode, failure_words, print_snapshot, printable_pages,
};
use diacraft_engine::{EngineError, guard, shown};
use diacraft_fonts::FontDb;
use diacraft_render::Renderer;
use egui::Context;
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::export::ExportPicker;
use crate::print_preview::Preview;

/// The most copies of a print.
pub const MAX_COPIES: u32 = 999;

/// What the person picks to print to when the service lists no printer, or to save what a printer would be given.
pub const PDF_WORD: &str = "pdf";

/// A printer the service lists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrinterInfo {
    /// What a job names the printer by.
    pub name: String,
    /// What the Print view shows; empty shows the name.
    pub label: String,
    /// The system's default printer.
    pub default: bool,
}

impl PrinterInfo {
    /// The words the Print view shows for it.
    pub fn shown(&self) -> &str {
        if self.label.trim().is_empty() { &self.name } else { &self.label }
    }
}

/// Two-sided printing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Duplex {
    /// Whatever the printer's own setting is.
    #[default]
    PrinterDefault,
    OneSided,
    LongEdge,
    ShortEdge,
}

impl Duplex {
    /// The word `print.set` takes and gives.
    pub const fn word(self) -> &'static str {
        match self {
            Duplex::PrinterDefault => "default",
            Duplex::OneSided => "off",
            Duplex::LongEdge => "long",
            Duplex::ShortEdge => "short",
        }
    }

    /// What the Print view calls it.
    pub const fn label(self) -> &'static str {
        match self {
            Duplex::PrinterDefault => "Printer default",
            Duplex::OneSided => "One-sided",
            Duplex::LongEdge => "Two-sided, flip on long edge",
            Duplex::ShortEdge => "Two-sided, flip on short edge",
        }
    }

    pub const ALL: [Duplex; 4] = [Duplex::PrinterDefault, Duplex::OneSided, Duplex::LongEdge, Duplex::ShortEdge];

    fn from_word(word: &str) -> Option<Duplex> {
        Duplex::ALL.into_iter().find(|d| d.word().eq_ignore_ascii_case(word))
    }
}

/// A job for the spooler: the PDF goes with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrintJob {
    /// `None`: the system's default printer.
    pub printer: Option<String>,
    /// The job's name in the print queue.
    pub title: String,
    pub copies: u32,
    pub collate: bool,
    pub duplex: Duplex,
    pub grayscale: bool,
}

/// Stops a job before it reaches the spooler, from any thread.
#[derive(Default)]
pub struct PrintCancel {
    cancelled: AtomicBool,
    hook: Mutex<Option<Box<dyn FnOnce() + Send>>>,
}

impl PrintCancel {
    pub fn new() -> PrintCancel {
        PrintCancel::default()
    }

    /// Asks for the job to stop. The service's hook, if it set one, runs now (once).
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
        let hook = self.hook.lock().ok().and_then(|mut h| h.take());
        if let Some(hook) = hook {
            hook();
        }
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }

    /// For a service: `hook` runs when the job is cancelled, at once if it already was. A spooler that has a cancel of its own calls it here.
    pub fn on_cancel(&self, hook: impl FnOnce() + Send + 'static) {
        if self.is_cancelled() {
            hook();
        } else if let Ok(mut slot) = self.hook.lock() {
            *slot = Some(Box::new(hook));
            // Cancelled between the check and the lock: nobody else will run it.
            if self.is_cancelled()
                && let Some(hook) = slot.take()
            {
                drop(slot);
                hook();
            }
        }
    }
}

/// The system's printing, as the desktop app supplies it. Both calls block, and the window calls them on a thread of its own.
pub trait PrintService: Send + Sync {
    /// The printers the system knows, with the default marked.
    fn printers(&self) -> Vec<PrinterInfo>;

    /// Sends `pdf` (a page for each sheet, all of one paper) as `job`. Gives the spooler's message, or the words of why it did not.
    fn submit(&self, pdf: &[u8], job: &PrintJob, cancel: &PrintCancel) -> Result<String, String>;
}

/// Where the print goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Destination {
    Printer(String),
    /// A PDF file of what a printer would be given.
    Pdf,
}

/// What to print: the Print view's Print What.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageRange {
    /// Print All Pages: every page that prints, in file order.
    All,
    /// Print Current Page: the page on view.
    Current,
    /// Current View: the part of the page on view that the drawing area shows.
    View,
    /// Print Selection: the shapes selected on the page on view.
    Selection,
    /// Custom Print: the pages from [`PrintChoices::from`] to [`PrintChoices::to`].
    Custom,
}

impl PageRange {
    pub const ALL: [PageRange; 5] = [PageRange::All, PageRange::Current, PageRange::View, PageRange::Selection, PageRange::Custom];

    /// The word `print.set` takes and gives, and the last part of the choice's element name.
    pub const fn word(self) -> &'static str {
        match self {
            PageRange::All => "all",
            PageRange::Current => "current",
            PageRange::View => "view",
            PageRange::Selection => "selection",
            PageRange::Custom => "custom",
        }
    }

    /// What the Print view calls it.
    pub const fn label(self) -> &'static str {
        match self {
            PageRange::All => "Print All Pages",
            PageRange::Current => "Print Current Page",
            PageRange::View => "Current View",
            PageRange::Selection => "Print Selection",
            PageRange::Custom => "Custom Print",
        }
    }

    /// What the choice prints, for its tip.
    pub const fn says(self) -> &'static str {
        match self {
            PageRange::All => "Print every page, in the order of the page tabs",
            PageRange::Current => "Print the page on view",
            PageRange::View => "Print the part of the page on view that the drawing area shows",
            PageRange::Selection => "Print only the shapes selected on the page on view",
            PageRange::Custom => "Print the pages from Pages to to, counted from 1",
        }
    }

    fn from_word(word: &str) -> Option<PageRange> {
        PageRange::ALL.into_iter().find(|r| r.word().eq_ignore_ascii_case(word))
    }
}

/// What the person has chosen in the Print view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrintChoices {
    /// `None` until the printers are listed and one is chosen for the person (the default printer, else the first, else a PDF).
    pub destination: Option<Destination>,
    pub copies: u32,
    pub collate: bool,
    pub duplex: Duplex,
    pub grayscale: bool,
    pub range: PageRange,
    /// Custom Print's Pages and to: the first and the last page, counted from 1 among the pages that print. Both are 1 at first.
    pub from: u32,
    pub to: u32,
}

impl Default for PrintChoices {
    fn default() -> PrintChoices {
        PrintChoices {
            destination: None,
            copies: 1,
            collate: true,
            duplex: Duplex::PrinterDefault,
            grayscale: false,
            range: PageRange::All,
            from: 1,
            to: 1,
        }
    }
}

impl PrintChoices {
    /// The colours the print is drawn in: the preview's, and the PDF's that a printer is given or a file saved.
    pub fn color(&self) -> PrintColor {
        if self.grayscale { PrintColor::Grayscale } else { PrintColor::Color }
    }
}

/// The printers: not asked for yet, being listed, or listed.
enum Printers {
    Unknown,
    Loading(Receiver<Vec<PrinterInfo>>),
    Ready(Vec<PrinterInfo>),
}

/// A plan, and what it is of: the drawing, print scope and visible source and clock fields.
struct Planned {
    key: (u64, u64, Pages),
    source: Option<PathBuf>,
    clock_key: Option<String>,
    plan: Result<Arc<JobPlan>, String>,
}

/// A job under way.
struct Running {
    /// What it prints to, for the words that tell its end.
    to: String,
    /// The PDF it writes, when it writes one: a host (the browser) hands it over when the job ends.
    pdf: Option<PathBuf>,
    rx: Receiver<Result<Sent, String>>,
    cancel: Arc<PrintCancel>,
}

/// What a job did.
struct Sent {
    sheets: usize,
    jobs: usize,
    receipts: Vec<String>,
    /// How many kinds of thing the pages left out or drew approximately.
    approximated: usize,
}

/// What the window keeps of printing.
pub struct PrintState {
    pub(crate) service: Option<Arc<dyn PrintService>>,
    pub(crate) pdf_picker: Option<ExportPicker>,
    pub(crate) choices: PrintChoices,
    printers: Printers,
    planned: Option<Planned>,
    pub(crate) header_footer: Option<header_footer::Dialog>,
    /// What the last plan printed, and a count that moves each time that changes: the preview's pictures are of a scope, so that the first sheet of
    /// Current View is not shown in place of the first sheet of Print All Pages.
    last_scope: Option<Pages>,
    pub(crate) scope_serial: u64,
    /// The sheet on view in the preview, from 0.
    pub(crate) sheet: usize,
    /// The preview's zoom in percent, or `None` for the whole sheet in the area.
    pub(crate) zoom: Option<f64>,
    pub(crate) pan: egui::Vec2,
    pub(crate) preview: Preview,
    /// The Save dialog of a PDF, on its thread.
    pdf_pick: Option<Receiver<Option<PathBuf>>>,
    running: Option<Running>,
    /// `print.start` asked for a print: the next frame begins it (the window command has no context to start a thread with). The file a program names is written in that
    /// later frame, so the automation roots in force when it asked go with it (`file_access::ScopeHandle`).
    want: Option<(Option<String>, diacraft_engine::file_access::ScopeHandle)>,
    /// The faces the job's text is laid out in.
    pub(crate) fonts: PrintFonts,
    /// How the last job ended, in words.
    pub(crate) outcome: Option<String>,
}

impl Default for PrintState {
    fn default() -> PrintState {
        PrintState {
            service: None,
            pdf_picker: None,
            choices: PrintChoices::default(),
            printers: Printers::Unknown,
            planned: None,
            header_footer: None,
            last_scope: None,
            scope_serial: 0,
            sheet: 0,
            zoom: None,
            pan: egui::Vec2::ZERO,
            preview: Preview::threaded(),
            pdf_pick: None,
            running: None,
            want: None,
            fonts: PrintFonts::System,
            outcome: None,
        }
    }
}

/// The faces a print is laid out in.
#[derive(Clone)]
pub(crate) enum PrintFonts {
    /// The faces the application found once and shares with its pictures, its previews and its commits (`DiacraftApp::with_fonts`).
    Shared(diacraft_engine::measure::SharedFonts),
    /// The machine's faces and the bundled ones, read for the job on its thread: a window that was given no shared database.
    System,
    /// The bundled faces alone, the same on every machine: a test.
    Bundled,
}

impl PrintFonts {
    /// The renderer of a print job. Where the machine's faces are read, or waited for, it is the job's thread that does it.
    pub(crate) fn renderer(self) -> Renderer {
        match self {
            PrintFonts::Shared(fonts) => Renderer::with_shared_fonts(fonts.get()),
            PrintFonts::System => Renderer::with_fonts(FontDb::system_and_bundled()),
            PrintFonts::Bundled => Renderer::with_fonts(FontDb::bundled()),
        }
    }
}

impl PrintState {
    /// The printers listed, if they have been.
    pub(crate) fn printer_list(&self) -> Option<&[PrinterInfo]> {
        match &self.printers {
            Printers::Ready(list) => Some(list),
            _ => None,
        }
    }

    pub(crate) fn printers_loading(&self) -> bool {
        matches!(self.printers, Printers::Loading(_))
    }

    /// Another drawing replaced the old one: its plan, its sheets and what was last said of printing it are forgotten, and the sheet on view is the first.
    pub(crate) fn began_another_drawing(&mut self) {
        self.planned = None;
        self.sheet = 0;
        self.pan = egui::Vec2::ZERO;
        self.preview.reset();
        self.outcome = None;
    }

    /// Forgets the printers, so that they are listed again.
    pub(crate) fn forget_printers(&mut self) {
        if !self.printers_loading() {
            self.printers = Printers::Unknown;
        }
    }

    /// What the choices come to, as `print.set` reads it back.
    pub(crate) fn destination_word(&self) -> Option<String> {
        self.choices.destination.as_ref().map(|d| match d {
            Destination::Printer(name) => name.clone(),
            Destination::Pdf => PDF_WORD.to_owned(),
        })
    }
}

fn bad(cmd: &str, msg: impl Into<String>) -> EngineError {
    EngineError::BadParams { cmd: cmd.to_owned(), msg: msg.into() }
}

impl DiacraftApp {
    /// Gives the window the system's printing. Without it the Print view offers the PDF alone.
    pub fn with_print_service(mut self, service: Arc<dyn PrintService>) -> DiacraftApp {
        self.ui.print.service = Some(service);
        self
    }

    /// Gives the window a native Save dialog to name the PDF of Save as PDF with. Without one, a PDF is written only to a path a program names.
    pub fn with_print_pdf_picker(mut self, picker: ExportPicker) -> DiacraftApp {
        self.ui.print.pdf_picker = Some(picker);
        self
    }

    /// What the person has chosen.
    pub fn print_choices(&self) -> &PrintChoices {
        &self.ui.print.choices
    }

    /// Whether anything of printing is still under way on another thread, or asked for and not begun: the printers being listed, the dialog of a PDF, a
    /// job, a preview being drawn. A test waits for it to be false.
    pub fn print_working(&self) -> bool {
        let p = &self.ui.print;
        p.printers_loading() || p.pdf_pick.is_some() || p.running.is_some() || p.want.is_some() || p.preview.busy()
    }

    /// Whether a print job (not a preview) is under way.
    pub fn printing_now(&self) -> bool {
        self.ui.print.running.is_some()
    }

    /// Whether the Save dialog of a PDF is on the screen.
    pub fn print_dialog_open(&self) -> bool {
        self.ui.print.pdf_pick.is_some()
    }

    /// Whether a print can begin now, by a program that names the file of a PDF itself: a drawing, a plan, nothing under way, and a service for a
    /// printer.
    fn print_ready(&mut self) -> bool {
        if self.ui.print.running.is_some()
            || self.print_dialog_open()
            || self.name_card_for(crate::file_host::Purpose::PrintPdf)
            || self.session().document().is_none()
        {
            return false;
        }
        if self.print_plan().is_err() {
            return false;
        }
        match self.ui.print.choices.destination {
            Some(Destination::Printer(_)) => self.ui.print.service.is_some(),
            Some(Destination::Pdf) => true,
            None => false,
        }
    }

    /// Whether Print can be pressed now: a print can begin, and a PDF has a dialog to name its file with.
    pub fn can_print(&mut self) -> bool {
        // A PDF is named with a file dialog, and one file dialog is open at a time (`file_dialog.rs`); a printer needs none.
        self.print_ready()
            && (self.ui.print.choices.destination != Some(Destination::Pdf)
                || ((self.ui.print.pdf_picker.is_some() || self.has_file_host()) && self.file_dialog().is_none()))
    }

    /// Whether the File view can show the Print page: a drawing is open.
    pub fn can_open_print(&self) -> bool {
        self.session().document().is_some()
    }

    /// Shows the Print page of the File view (Ctrl+P): a label being typed is sent first, and the sheet on view starts at the first.
    pub(crate) fn open_print_view(&mut self) {
        if !self.can_open_print() {
            return;
        }
        self.commit_pending_text();
        if self.ui.backstage != Some(crate::state::BackstagePage::Print) {
            self.ui.print.sheet = 0;
            self.ui.print.pan = egui::Vec2::ZERO;
        }
        self.ui.backstage = Some(crate::state::BackstagePage::Print);
    }

    /// What the choices print now: the page on view, the part of it the drawing area shows and the shapes selected on it are the window's.
    pub(crate) fn print_pages(&mut self) -> Pages {
        let c = &self.ui.print.choices;
        let (range, from, to) = (c.range, c.from, c.to);
        let page = self.current_page();
        match (range, page) {
            (PageRange::All, _) => Pages::All,
            (PageRange::Custom, _) => Pages::Custom { from, to },
            (PageRange::Current, Some(id)) => Pages::One(id),
            (PageRange::View, Some(id)) => Pages::View { page: id, area: self.part_in_view(id) },
            (PageRange::Selection, Some(id)) => Pages::Selection { page: id, shapes: self.selection_here().map(|(_, ids)| ids).unwrap_or_default() },
            (_, None) => Pages::All,
        }
    }

    /// The part of `page` the drawing area shows, in its paper inches (y up): the page's view, or the whole page fitted where it has none yet.
    fn part_in_view(&mut self, page: u32) -> diacraft_engine::print::Rect {
        let area = self.view_area();
        let size = self.current_page_size();
        let view = self.ui.views.get(&page).copied().unwrap_or_else(|| crate::canvas::view::View::fit_page(area, size));
        let ((x0, y0), (x1, y1)) = view.visible(area);
        diacraft_engine::print::Rect::new(x0, y0, x1, y1)
    }

    /// How many pages a print of the whole drawing covers: what Custom Print counts its pages among.
    pub(crate) fn printable_page_count(&self) -> usize {
        self.session().document().map_or(0, |doc| printable_pages(doc).len())
    }

    /// What a print of the choices puts on paper now, kept until the drawing or what is printed changes (the page on view, the part in view, the
    /// selection, the range). The words of why not, when it cannot be planned.
    pub(crate) fn print_plan(&mut self) -> Result<Arc<JobPlan>, String> {
        if self.session().document().is_none() {
            return Err("There is no drawing to print.".to_owned());
        }
        let pages = self.print_pages();
        if self.ui.print.last_scope.as_ref() != Some(&pages) {
            self.ui.print.scope_serial = self.ui.print.scope_serial.wrapping_add(1);
            self.ui.print.last_scope = Some(pages.clone());
        }
        let key = (self.ui.pictures.generation(), self.session().revision(), pages);
        let origin = PrintOrigin::from_session(self.session());
        let clock_key = self.session().document().and_then(|doc| origin.preview_clock_key(doc));
        if let Some(p) = &self.ui.print.planned {
            if p.key == key && p.source == origin.source {
                // Let a slow sheet finish. After the preview polls it, plan once with the latest time.
                if p.clock_key == clock_key || self.ui.print.preview.busy() {
                    return p.plan.clone();
                }
                self.ui.print.preview.refresh_clock();
            } else if p.source != origin.source || p.clock_key != clock_key {
                self.ui.print.scope_serial = self.ui.print.scope_serial.wrapping_add(1);
            }
        }
        let Some(doc) = self.session().document() else { return Err("There is no drawing to print.".to_owned()) };
        let plan = diacraft_engine::print::plan_with_origin(doc, key.2.clone(), &origin).map(Arc::new).map_err(|e| sentence(&e.to_string()));
        self.ui.print.planned = Some(Planned { key, source: origin.source, clock_key, plan: plan.clone() });
        plan
    }

    /// Starts listing the printers if they have not been (on a thread: the spooler may be slow). Without a service there are none to list.
    pub(crate) fn print_list_printers(&mut self, ctx: &Context) {
        if !matches!(self.ui.print.printers, Printers::Unknown) {
            return;
        }
        let Some(service) = self.ui.print.service.clone() else {
            self.ui.print.printers = Printers::Ready(Vec::new());
            self.choose_default_destination();
            return;
        };
        let (tx, rx) = channel();
        let wake = ctx.clone();
        let spawned = std::thread::Builder::new().name("diacraft-printers".into()).spawn(move || {
            // A service that panics lists no printers.
            let list = guard::catch_panic(|| service.printers()).unwrap_or_default();
            let _ = tx.send(list);
            wake.request_repaint();
        });
        match spawned {
            Ok(_) => self.ui.print.printers = Printers::Loading(rx),
            Err(_) => {
                self.ui.print.printers = Printers::Ready(Vec::new());
                self.choose_default_destination();
            }
        }
    }

    /// The system's default printer, else the first, else a PDF: what the person starts with, unless they have chosen.
    fn choose_default_destination(&mut self) {
        if self.ui.print.choices.destination.is_some() {
            return;
        }
        let chosen = match self.ui.print.printer_list() {
            Some(list) => list.iter().find(|p| p.default).or(list.first()).map(|p| Destination::Printer(p.name.clone())),
            None => None,
        };
        self.ui.print.choices.destination = Some(chosen.unwrap_or(Destination::Pdf));
    }

    /// Takes the answers of the threads: the printers, the dialog of a PDF, the job. Runs before every frame.
    pub(crate) fn advance_print(&mut self, ctx: &Context) {
        if let Printers::Loading(rx) = &self.ui.print.printers {
            match rx.try_recv() {
                Ok(list) => {
                    self.ui.print.printers = Printers::Ready(list);
                    // A destination that is a printer the list no longer has is dropped.
                    if let (Some(Destination::Printer(name)), Some(list)) = (&self.ui.print.choices.destination, self.ui.print.printer_list())
                        && !list.iter().any(|p| &p.name == name)
                    {
                        self.ui.print.choices.destination = None;
                    }
                    self.choose_default_destination();
                    ctx.request_repaint();
                }
                Err(TryRecvError::Disconnected) => {
                    self.ui.print.printers = Printers::Ready(Vec::new());
                    self.choose_default_destination();
                }
                Err(TryRecvError::Empty) => ctx.request_repaint_after(std::time::Duration::from_millis(100)),
            }
        }
        if let Some(rx) = &self.ui.print.pdf_pick {
            match rx.try_recv() {
                Ok(Some(path)) => {
                    self.ui.print.pdf_pick = None;
                    self.print_pdf_to(ctx, path);
                }
                Ok(None) | Err(TryRecvError::Disconnected) => self.ui.print.pdf_pick = None,
                Err(TryRecvError::Empty) => ctx.request_repaint_after(std::time::Duration::from_millis(250)),
            }
        }
        if let Some((path, scope)) = self.ui.print.want.take() {
            scope.run(|| self.begin_print(ctx, path));
        }
        self.advance_print_job(ctx);
    }

    fn advance_print_job(&mut self, ctx: &Context) {
        let Some(running) = &self.ui.print.running else { return };
        let outcome = match running.rx.try_recv() {
            Ok(outcome) => outcome,
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(250));
                return;
            }
            Err(TryRecvError::Disconnected) => Err("the print stopped without an answer".to_owned()),
        };
        let (to, pdf) = (running.to.clone(), running.pdf.clone());
        self.ui.print.running = None;
        let name = self.display_name();
        match outcome {
            Ok(sent) => {
                let text = sent_text(&name, &to, &sent);
                self.opening.banner = None;
                self.ui.print.outcome = Some(text.clone());
                self.set_notice(&text);
                // In the browser the engine wrote the PDF in memory: it is handed to the person now.
                if let Some(pdf) = pdf {
                    self.hand_over(ctx, &pdf, &text, "");
                }
            }
            Err(why) => {
                if let Some(pdf) = pdf {
                    self.release_file(&pdf);
                }
                let text = format!("{name} was not printed to {to}. {}", sentence(&shown(&why, 300)));
                self.ui.print.outcome = Some(text.clone());
                self.opening.banner = Some(text);
            }
        }
        ctx.request_repaint();
    }

    /// Print: begins the job for the destination. A PDF with no path asks for one with the Save dialog; a program's path skips it.
    pub(crate) fn begin_print(&mut self, ctx: &Context, path: Option<String>) {
        self.commit_pending_text();
        // A PDF with no name asks with a file dialog, and one is open at a time (`file_dialog.rs`): the person is told why nothing happened.
        if path.is_none() && self.ui.print.choices.destination == Some(Destination::Pdf) && self.refuse_while_a_file_dialog_is_open() {
            return;
        }
        // The button needs a dialog for a PDF; a program that names the file does not.
        if !(if path.is_some() { self.print_ready() } else { self.can_print() }) {
            return;
        }
        match self.ui.print.choices.destination.clone() {
            Some(Destination::Printer(name)) => self.print_to_printer(ctx, name),
            Some(Destination::Pdf) => match path {
                Some(path) => self.print_pdf_text(ctx, &path),
                None => self.ask_for_pdf(ctx),
            },
            None => {}
        }
    }

    /// The Save dialog of a PDF, on its thread.
    fn ask_for_pdf(&mut self, ctx: &Context) {
        let suggestion =
            format!("{}.pdf", Path::new(&self.display_name()).file_stem().map_or_else(|| "Drawing".into(), |s| s.to_string_lossy().into_owned()));
        // With a host (the browser) the page names the file, or the window's own card does (`file_host.rs`).
        if self.has_file_host() {
            let request = crate::save_kinds::SaveRequest { name: suggestion, kinds: DiacraftApp::pdf_kinds(), directory: None };
            self.ui.print.pdf_pick = self.ask_for_name(ctx, crate::file_host::Purpose::PrintPdf, request);
            return;
        }
        let Some(picker) = self.ui.print.pdf_picker.clone() else { return };
        let (tx, rx) = channel();
        let wake = ctx.clone();
        let spawned = std::thread::Builder::new().name("diacraft-print-dialog".into()).spawn(move || {
            // A dialog that panics is no file chosen.
            let chosen = guard::catch_panic(|| picker(suggestion)).ok().flatten();
            let _ = tx.send(chosen);
            wake.request_repaint();
        });
        match spawned {
            Ok(_) => self.ui.print.pdf_pick = Some(rx),
            Err(e) => self.set_notice(&format!("The file dialog could not be started: {e}")),
        }
    }

    /// The file a person chose for the PDF: the type is `.pdf`, added when the name has none; any other type is told in words.
    pub(crate) fn print_pdf_to(&mut self, ctx: &Context, path: PathBuf) {
        let Some(text) = path.to_str() else {
            self.opening.banner = Some("That file name is not text DiaCraft can use, so nothing was printed.".to_owned());
            return;
        };
        let name = path.file_name().map_or_else(|| "the PDF".to_owned(), |n| shown(&n.to_string_lossy(), 64));
        let (text, typed) = match path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()) {
            Some(e) if e == "pdf" => (text.to_owned(), false),
            None => (format!("{text}.pdf"), true),
            Some(other) => {
                self.opening.banner = Some(format!(
                    "{name} was not printed: what a printer would be given is saved as a PDF, and \".{}\" is not one. Name the file with .pdf.",
                    shown(&other, 16)
                ));
                return;
            }
        };
        if crate::export::is_own_file(Path::new(&text), self.session().path()) {
            let name = shown(&Path::new(&text).file_name().map_or_else(|| "that file".to_owned(), |n| n.to_string_lossy().into_owned()), 64);
            self.opening.banner =
                Some(format!("{name} was not printed: that is the drawing's own file, which a print never writes. Choose another name."));
            return;
        }
        if typed && crate::ask::is_there(&text) {
            self.saving.replacing = Some(crate::ask::Replacing::Print(PathBuf::from(text)));
            self.saving.replacing_scope = diacraft_engine::file_access::ScopeHandle::capture();
            ctx.request_repaint();
            return;
        }
        self.print_pdf_text(ctx, &text);
    }

    /// Writes what a printer would be given to `text`, a PDF, with the engine's `file.print` operation, on a thread that holds a
    /// copy of the drawing (as an export does), so that the window is never held.
    pub(crate) fn print_pdf_text(&mut self, ctx: &Context, text: &str) {
        self.commit_pending_text();
        let name = shown(&Path::new(text).file_name().map_or_else(|| "the PDF".to_owned(), |n| n.to_string_lossy().into_owned()), 64);
        if crate::export::is_own_file(Path::new(text), self.session().path()) {
            self.opening.banner =
                Some(format!("{name} was not printed: that is the drawing's own file, which a print never writes. Choose another name."));
            return;
        }
        let Some(document) = self.session().document().cloned() else { return };
        let origin = PrintOrigin::from_session(self.session());
        let mut params = self.print_pages().params();
        params.insert("path".to_owned(), json!(text));
        params.insert("color".to_owned(), json!(self.ui.print.choices.color().word()));
        let params = Value::Object(params);
        let (tx, rx) = channel();
        let wake = ctx.clone();
        let spawned = self.run_in_background("diacraft-print-pdf", move || {
            let outcome = guard::catch_panic(|| print_snapshot(&document, &origin, &params))
                .unwrap_or_else(|msg| Err(EngineError::Internal { cmd: "file.print".to_owned(), msg }));
            let outcome = outcome.map_err(|e| match e {
                EngineError::Failed { msg, .. } | EngineError::BadParams { msg, .. } => msg,
                EngineError::Internal { .. } => "DiaCraft met an internal problem while printing. Please report this bug.".to_owned(),
                other => other.to_string(),
            });
            let _ = tx.send(outcome.map(|done| sent_from_command(&done)));
            wake.request_repaint();
        });
        if spawned.is_err() {
            self.opening.banner = Some(format!("{name} was not printed: this build cannot work in the background."));
            return;
        }
        self.ui.print.outcome = None;
        self.set_work_notice(&format!("Saving {name}..."));
        self.ui.print.running = Some(Running { to: name, pdf: Some(PathBuf::from(text)), rx, cancel: Arc::new(PrintCancel::new()) });
        ctx.request_repaint();
    }

    /// Sends the drawing to `printer`: the PDF of each run of sheets that share a paper, as a job each, on a thread.
    fn print_to_printer(&mut self, ctx: &Context, printer: String) {
        let Some(service) = self.ui.print.service.clone() else { return };
        let Some(document) = self.session().document().cloned() else { return };
        let pages = self.print_pages();
        let origin = PrintOrigin::from_session(self.session());
        let c = self.ui.print.choices.clone();
        let job = PrintJob {
            printer: Some(printer.clone()),
            title: shown(&self.display_name(), 120),
            copies: c.copies.clamp(1, MAX_COPIES),
            collate: c.collate,
            duplex: c.duplex,
            grayscale: c.grayscale,
        };
        let fonts = self.ui.print.fonts.clone();
        let cancel = Arc::new(PrintCancel::new());
        let (tx, rx) = channel();
        let (wake, held) = (ctx.clone(), Arc::clone(&cancel));
        let spawned = std::thread::Builder::new().name("diacraft-print".into()).spawn(move || {
            let outcome =
                guard::catch_panic(|| send_to_printer(service.as_ref(), &document, pages, &origin, &job, fonts, &held)).unwrap_or_else(|msg| {
                    Err(format!("DiaCraft met an internal problem while printing ({}). Please report this bug.", shown(&msg, 120)))
                });
            let _ = tx.send(outcome);
            wake.request_repaint();
        });
        if spawned.is_err() {
            self.opening.banner = Some("The drawing was not printed: this build cannot work in the background.".to_owned());
            return;
        }
        let label =
            self.ui.print.printer_list().and_then(|l| l.iter().find(|p| p.name == printer)).map_or_else(|| printer.clone(), |p| p.shown().to_owned());
        self.ui.print.outcome = None;
        self.set_work_notice(&format!("Sending {} to {}...", self.display_name(), shown(&label, 64)));
        self.ui.print.running = Some(Running { to: shown(&label, 64), pdf: None, rx, cancel });
        ctx.request_repaint();
    }

    /// Stops the job under way, if it has not reached the spooler.
    pub fn cancel_print(&mut self) {
        if let Some(running) = &self.ui.print.running {
            running.cancel.cancel();
        }
    }

    /// `print.set`: the choices and the sheet on view.
    pub(crate) fn print_set(&mut self, p: &Map<String, Value>) -> Result<(), EngineError> {
        const ID: &str = "print.set";
        let text = |key: &str| match p.get(key) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(s)) => Ok(Some(s.as_str())),
            Some(_) => Err(bad(ID, format!("`{key}` must be text"))),
        };
        let mut next = self.ui.print.choices.clone();
        if let Some(printer) = text("printer")? {
            next.destination = Some(if printer.eq_ignore_ascii_case(PDF_WORD) {
                Destination::Pdf
            } else {
                let list = self.ui.print.printer_list().ok_or_else(|| {
                    bad(ID, "the printers are not listed yet: open the Print view and wait for them (`print` in the window state says when)")
                })?;
                let found = list.iter().find(|q| q.name == printer).ok_or_else(|| {
                    let names: Vec<String> = list.iter().map(|q| shown(&q.name, 48)).collect();
                    bad(ID, format!("no printer `{}`; the printers are: {}, or `pdf`", shown(printer, 48), names.join(", ")))
                })?;
                Destination::Printer(found.name.clone())
            });
        }
        match p.get("copies") {
            None | Some(Value::Null) => {}
            Some(v) => {
                next.copies = v
                    .as_u64()
                    .and_then(|n| u32::try_from(n).ok())
                    .filter(|n| (1..=MAX_COPIES).contains(n))
                    .ok_or_else(|| bad(ID, format!("`copies` must be a whole number from 1 to {MAX_COPIES}")))?;
            }
        }
        match p.get("collate") {
            None | Some(Value::Null) => {}
            Some(Value::Bool(b)) => next.collate = *b,
            Some(_) => return Err(bad(ID, "`collate` must be true or false")),
        }
        if let Some(word) = text("two_sided")? {
            next.duplex = Duplex::from_word(word).ok_or_else(|| bad(ID, "`two_sided` must be default, off, long or short"))?;
        }
        if let Some(word) = text("color")? {
            next.grayscale = match word.to_ascii_lowercase().as_str() {
                "color" | "colour" => false,
                "grayscale" | "greyscale" | "black" => true,
                _ => return Err(bad(ID, "`color` must be color or grayscale")),
            };
        }
        // Custom Print's Pages and to: a change to either chooses Custom Print, unless `pages` says otherwise; both are judged against the
        // pages the drawing prints, and a range past them or running backwards is refused in the engine's words.
        let whole = |key: &str| match p.get(key) {
            None | Some(Value::Null) => Ok(None),
            Some(v) => {
                v.as_u64().and_then(|n| u32::try_from(n).ok()).map(Some).ok_or_else(|| bad(ID, format!("`{key}` must be a whole number from 1")))
            }
        };
        let (from, to) = (whole("from")?, whole("to")?);
        if from.is_some() || to.is_some() {
            let (f, t) = (from.unwrap_or(next.from), to.unwrap_or(next.to));
            let count = self.printable_page_count();
            if diacraft_engine::print::custom_range(f, t, count).is_none() {
                return Err(bad(ID, sentence(&PrintError::PagesOutOfRange { from: f, to: t, count }.to_string())));
            }
            (next.from, next.to, next.range) = (f, t, PageRange::Custom);
        }
        if let Some(word) = text("pages")? {
            next.range = PageRange::from_word(word).ok_or_else(|| bad(ID, "`pages` must be all, current, view, selection or custom"))?;
            if next.range == PageRange::Selection && self.selection_here().is_none() {
                return Err(bad(ID, "nothing is selected on the page on view: select the shapes to print, then choose Print Selection"));
            }
        }
        let sheet = match p.get("sheet") {
            None | Some(Value::Null) => None,
            Some(v) => Some(
                v.as_u64()
                    .filter(|n| *n >= 1)
                    .and_then(|n| usize::try_from(n - 1).ok())
                    .ok_or_else(|| bad(ID, "`sheet` must be a whole number from 1"))?,
            ),
        };
        let zoom = match p.get("zoom") {
            None | Some(Value::Null) => None,
            Some(Value::String(s)) if s.eq_ignore_ascii_case("fit") => Some(None),
            Some(v) => Some(Some(
                v.as_f64()
                    .filter(|z| z.is_finite() && (MIN_ZOOM..=MAX_ZOOM).contains(z))
                    .ok_or_else(|| bad(ID, format!("`zoom` must be `fit` or a number of percent from {MIN_ZOOM} to {MAX_ZOOM}")))?,
            )),
        };
        // Nothing is changed until every part is judged.
        if (next.range, next.from, next.to) != (self.ui.print.choices.range, self.ui.print.choices.from, self.ui.print.choices.to) {
            self.ui.print.sheet = 0;
            self.ui.print.pan = egui::Vec2::ZERO;
        }
        self.ui.print.choices = next;
        if let Some(sheet) = sheet {
            let count = self.print_plan().map(|plan| plan.sheet_count()).unwrap_or(0);
            self.ui.print.sheet = sheet.min(count.saturating_sub(1));
            self.ui.print.pan = egui::Vec2::ZERO;
        }
        if let Some(zoom) = zoom {
            self.ui.print.zoom = zoom;
            self.ui.print.pan = egui::Vec2::ZERO;
        }
        // The answer is the window's state, which reads the plan kept: planned again now, it says the sheets of the choices just set. A plan that cannot be made
        // is kept with its words (`plan_error`), so the result is not needed here.
        let _ = self.print_plan();
        Ok(())
    }

    /// `print.start`: asks for the print; the next frame begins it.
    pub(crate) fn print_start(&mut self, p: &Map<String, Value>) -> Result<(), EngineError> {
        const ID: &str = "print.start";
        let path = match p.get("path") {
            None | Some(Value::Null) => None,
            Some(Value::String(s)) => Some(s.clone()),
            Some(_) => return Err(bad(ID, "`path` must be text")),
        };
        if self.ui.print.running.is_some() {
            return Err(EngineError::Failed { cmd: ID.to_owned(), msg: "a print is already under way".to_owned() });
        }
        if let Err(why) = self.print_plan() {
            return Err(EngineError::Failed { cmd: ID.to_owned(), msg: why });
        }
        match &self.ui.print.choices.destination {
            Some(Destination::Pdf) if path.is_none() => {
                return Err(bad(ID, "the destination is a PDF: give `path`, the file to write (a program opens no dialog)"));
            }
            Some(Destination::Printer(_)) if path.is_some() => return Err(bad(ID, "`path` is for a PDF; the destination is a printer")),
            Some(Destination::Printer(_)) if self.ui.print.service.is_none() => {
                return Err(EngineError::Failed { cmd: ID.to_owned(), msg: "this window has no printing service".to_owned() });
            }
            Some(_) => {}
            None => {
                return Err(EngineError::Failed {
                    cmd: ID.to_owned(),
                    msg: "no destination is chosen yet: the printers are still being listed, or `print.set` with `printer`".to_owned(),
                });
            }
        }
        self.ui.print.want = Some((path, diacraft_engine::file_access::ScopeHandle::capture()));
        Ok(())
    }

    /// The Print view's state as `window_state` gives it.
    pub(crate) fn print_state_json(&self) -> Value {
        let p = &self.ui.print;
        let (sheets, plan_error) = match p.planned.as_ref().map(|x| &x.plan) {
            Some(Ok(plan)) => (Some(plan.sheet_count()), None),
            Some(Err(why)) => (None, Some(why.clone())),
            None => (None, None),
        };
        // What the plan prints: its pages, the part in view of Current View and the shapes of Print Selection.
        let plan = p.planned.as_ref().and_then(|x| x.plan.as_ref().ok());
        let planned_pages = plan.map(|plan| plan.pages.iter().map(|page| page.page).collect::<Vec<u32>>());
        let area = plan.and_then(|plan| plan.pages.first()).and_then(|page| page.area).map(diacraft_engine::print::area_json);
        let shapes = plan
            .and_then(|plan| plan.pages.first())
            .and_then(|page| page.sheets.first())
            .and_then(|sheet| sheet.shapes.as_ref())
            .map(|ids| ids.to_vec());
        json!({
            "destination": p.destination_word(),
            "copies": p.choices.copies,
            "collate": p.choices.collate,
            "two_sided": p.choices.duplex.word(),
            "color": if p.choices.grayscale { "grayscale" } else { "color" },
            "pages": p.choices.range.word(),
            "from": p.choices.from,
            "to": p.choices.to,
            "planned": planned_pages,
            "area": area,
            "shapes": shapes,
            "sheet": p.sheet + 1,
            "sheets": sheets,
            "zoom": p.zoom,
            "plan_error": plan_error,
            "printers": p.printer_list().map(|l| l.iter().map(|q| q.name.clone()).collect::<Vec<_>>()),
            "service": p.service.is_some(),
            "busy": self.print_working(),
            "last": p.outcome,
            "preview": {
                "requested": p.preview.requested,
                "received": p.preview.received,
                "drawn": p.preview.shown_for(self.ui.pictures.generation(), p.scope_serial, p.sheet).is_some(),
                "lost": p.preview.lost(),
            },
        })
    }
}

/// Which of Custom Print's spinners is turned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Spinner {
    From,
    To,
}

/// Custom Print's Pages and to after a press of a spinner's button (`up` or down), among `count` pages: each stays from 1 to `count` (a press
/// past an end changes nothing), Pages raised past to takes to with it, and to lowered under Pages takes Pages with it, so the range never runs
/// backwards. A range that ran backwards or past `count` before is put right by the press.
pub(crate) fn spin((from, to): (u32, u32), count: u32, which: Spinner, up: bool) -> (u32, u32) {
    let count = count.max(1);
    let (from, to) = (from.clamp(1, count), to.clamp(1, count));
    match (which, up) {
        (Spinner::From, true) => {
            let from = from.saturating_add(1).min(count);
            (from, to.max(from))
        }
        (Spinner::From, false) => {
            let from = from.saturating_sub(1).max(1);
            (from, to.max(from))
        }
        (Spinner::To, true) => {
            let to = to.saturating_add(1).min(count);
            (from.min(to), to)
        }
        (Spinner::To, false) => {
            let to = to.saturating_sub(1).max(1);
            (from.min(to), to)
        }
    }
}

/// The least and most zoom of the preview, in percent. 100 is a sheet at its real size (96 points to an inch).
pub const MIN_ZOOM: f64 = 25.0;
pub const MAX_ZOOM: f64 = 400.0;

/// A sentence: the first letter up, a full stop at the end.
pub(crate) fn sentence(msg: &str) -> String {
    let mut chars = msg.trim().chars();
    let text = chars.next().map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect());
    if text.ends_with('.') { text } else { format!("{text}.") }
}

fn plural(n: usize, one: &str, many: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {many}") }
}

/// "Sent plan.vsdx to Office: 6 sheets." and, when pages left something out, how many kinds.
fn sent_text(name: &str, to: &str, sent: &Sent) -> String {
    let jobs = if sent.jobs > 1 { format!(" in {}", plural(sent.jobs, "job", "jobs")) } else { String::new() };
    let verb = if to.to_ascii_lowercase().ends_with(".pdf") { "Saved" } else { "Sent" };
    let what = if verb == "Saved" { format!("Saved the print of {name} as {to}") } else { format!("Sent {name} to {to}") };
    let mut text = format!("{what}: {}{jobs}.", plural(sent.sheets, "sheet", "sheets"));
    let receipts: Vec<&str> = sent.receipts.iter().map(String::as_str).filter(|r| !r.trim().is_empty()).collect();
    if !receipts.is_empty() {
        text.push_str(&format!(" ({})", shown(&receipts.join("; "), 160)));
    }
    match sent.approximated {
        0 => {}
        1 => text.push_str(" One kind of thing on the pages was left out or drawn approximately."),
        n => text.push_str(&format!(" {n} kinds of things on the pages were left out or drawn approximately.")),
    }
    text
}

/// What `file.print` answered, as what a job did.
fn sent_from_command(done: &Value) -> Sent {
    let kinds = done
        .get("skipped")
        .and_then(Value::as_array)
        .map_or(0, |list| list.iter().filter(|s| s.get("kind").and_then(Value::as_str).is_some_and(|k| k != "Guide")).count());
    Sent {
        sheets: done.get("sheet_count").and_then(Value::as_u64).and_then(|n| usize::try_from(n).ok()).unwrap_or(0),
        jobs: 1,
        receipts: Vec::new(),
        approximated: kinds,
    }
}

/// The work of a job to a printer, on its thread: plan, then for each run of sheets that share a paper make the PDF and hand it to the service.
fn send_to_printer(
    service: &dyn PrintService,
    document: &Document,
    pages: Pages,
    origin: &PrintOrigin,
    job: &PrintJob,
    fonts: PrintFonts,
    cancel: &PrintCancel,
) -> Result<Sent, String> {
    let plan = diacraft_engine::print::plan_with_origin(document, pages, origin).map_err(|e| e.to_string())?;
    let mut renderer = fonts.renderer();
    let color = if job.grayscale { PrintColor::Grayscale } else { PrintColor::Color };
    let options = PrintOptions { text: TextMode::AsText, title: Some(job.title.clone()), color, ..PrintOptions::default() };
    let runs = plan.runs();
    let mut sent = Sent { sheets: 0, jobs: runs.len(), receipts: Vec::new(), approximated: 0 };
    let mut kinds: Vec<diacraft_render::SkipKind> = Vec::new();
    for run in &runs {
        if cancel.is_cancelled() {
            return Err("the print was cancelled before anything was sent to the printer".to_owned());
        }
        let printed =
            diacraft_engine::print::pdf(&mut renderer, document, &plan, run.first..run.first + run.count, &options).map_err(|e| failure_words(&e))?;
        for s in &printed.skipped {
            if s.kind != diacraft_render::SkipKind::Guide && !kinds.contains(&s.kind) {
                kinds.push(s.kind);
            }
        }
        let receipt = service.submit(&printed.bytes, job, cancel)?;
        sent.receipts.push(receipt);
        sent.sheets += run.count;
    }
    sent.approximated = kinds.len();
    Ok(sent)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_ticks_keep_the_completed_sheet_visible_and_do_not_restart_a_pending_render() {
        let ctx = Context::default();
        let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None);
        app.ui.print.preview = Preview::inline_bundled();
        app.execute("file.new", &json!({})).unwrap();
        app.execute("file.set_print_header_footer", &json!({"header_left": "&t"})).unwrap();
        let generation = app.ui.pictures.generation();
        let revision = app.session.revision();
        let doc = app.session.document().unwrap().clone();
        let request = |app: &mut DiacraftApp, second| {
            app.session.pin_clock(Some(second));
            let plan = app.print_plan().unwrap();
            let (_, sheet) = plan.sheet(0).unwrap();
            let p = &mut app.ui.print;
            p.preview.want(&ctx, &doc, (generation, revision, p.scope_serial), 0, sheet, (24.0, p.choices.color()));
            p.preview.shown_for(generation, p.scope_serial, 0).map(|s| s.texture.id())
        };

        assert_eq!(request(&mut app, 0), None);
        // The Print view polls before planning. The first picture arrives in a later second.
        app.ui.print.preview.poll(&ctx);
        let first = request(&mut app, 1).expect("show the first sheet while its time refreshes");
        assert_eq!(app.ui.print.preview.requested, 2);
        assert_eq!(request(&mut app, 2), Some(first));
        assert_eq!(app.ui.print.preview.requested, 2, "let the pending picture finish");
        app.ui.print.preview.poll(&ctx);
        let second = request(&mut app, 3).unwrap();
        assert_ne!(second, first);
        assert_eq!(app.ui.print.preview.requested, 3, "one request for the latest time");
        app.ui.print.preview.poll(&ctx);
        assert_ne!(request(&mut app, 3).unwrap(), second);
        assert_eq!(app.ui.print.preview.requested, 3, "the current picture is reused");

        app.ui.print.choices.range = PageRange::Current;
        assert_eq!(request(&mut app, 3), None, "a different print scope cannot reuse the sheet");
    }

    #[test]
    fn a_cancel_runs_the_hook_once_whenever_it_comes() {
        let ran = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let early = PrintCancel::new();
        let r = Arc::clone(&ran);
        early.on_cancel(move || {
            r.fetch_add(1, Ordering::SeqCst);
        });
        assert_eq!(ran.load(Ordering::SeqCst), 0);
        early.cancel();
        early.cancel();
        assert_eq!(ran.load(Ordering::SeqCst), 1, "once");
        assert!(early.is_cancelled());
        // A hook set after the cancel runs at once.
        let r = Arc::clone(&ran);
        early.on_cancel(move || {
            r.fetch_add(1, Ordering::SeqCst);
        });
        assert_eq!(ran.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn the_words_of_a_result_are_sentences_with_no_command_in_them() {
        assert_eq!(sentence("the margins leave no room"), "The margins leave no room.");
        assert_eq!(sentence("Done."), "Done.");
        let sent = Sent { sheets: 6, jobs: 2, receipts: vec!["request id is Office-12".into(), String::new()], approximated: 2 };
        let text = sent_text("plan.vsdx", "Office", &sent);
        assert_eq!(
            text,
            "Sent plan.vsdx to Office: 6 sheets in 2 jobs. (request id is Office-12) 2 kinds of things on the pages were left out or drawn approximately."
        );
        let one = sent_text("a", "x.pdf", &Sent { sheets: 1, jobs: 1, receipts: vec![], approximated: 0 });
        assert_eq!(one, "Saved the print of a as x.pdf: 1 sheet.");
    }

    #[test]
    fn the_spinners_keep_the_range_from_1_to_the_count_and_never_backwards() {
        use Spinner::{From, To};
        assert_eq!(spin((1, 1), 3, From, true), (2, 2), "Pages past to takes to with it");
        assert_eq!(spin((2, 2), 3, To, true), (2, 3));
        assert_eq!(spin((2, 3), 3, To, true), (2, 3), "to goes no further than the count");
        assert_eq!(spin((3, 3), 3, From, true), (3, 3));
        assert_eq!(spin((3, 3), 3, To, false), (2, 2), "to under Pages takes Pages with it");
        assert_eq!(spin((1, 2), 3, From, false), (1, 2), "Pages goes no lower than 1");
        assert_eq!(spin((5, 9), 3, From, false), (2, 3), "a range past the count is put right");
        assert_eq!(spin((0, 0), 0, To, true), (1, 1), "a drawing of no pages counts one");
        for count in 1..6 {
            for from in 0..8 {
                for to in 0..8 {
                    for which in [From, To] {
                        for up in [true, false] {
                            let (f, t) = spin((from, to), count, which, up);
                            assert!(1 <= f && f <= t && t <= count, "({from}, {to}) of {count}: ({f}, {t})");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn page_range_words_round_trip() {
        for r in PageRange::ALL {
            assert_eq!(PageRange::from_word(r.word()), Some(r));
        }
        assert_eq!(PageRange::from_word("VIEW"), Some(PageRange::View));
        assert_eq!(PageRange::from_word("some"), None);
    }

    #[test]
    fn two_sided_words_round_trip() {
        for d in Duplex::ALL {
            assert_eq!(Duplex::from_word(d.word()), Some(d));
        }
        assert_eq!(Duplex::from_word("LONG"), Some(Duplex::LongEdge));
        assert_eq!(Duplex::from_word("both"), None);
    }
}
