//! What the browser's file handling decides without touching the browser: which names a chooser offers, how a file is read in pieces, what a download is called and what type it is, and the
//! words a refused file is told in. It builds for every target, so the tests run it on the desktop; `web_files` (on `wasm32` only) is the part that meets the browser and uses all of this.
//!
//! The rules of what a file may be (the budgets, the refusals) are the engine's: [`diacraft_engine::memfs::admit`] judges a file from its size **before a byte of it is read**, with the rule `file.open`
//! applies, so a file the engine would refuse is refused here at once and the page never makes room for it (a WebAssembly memory only grows).

use std::path::{Path, PathBuf};

use diacraft_engine::OpenProblem;
use diacraft_engine::shown;
use diacraft_ui_egui::{Want, refusal_text};

/// The size of the pieces a file is read in: a piece is copied from the browser's own memory into the page's, so the browser holds this much of a file twice at most, and the page can draw a frame
/// between two pieces.
pub const CHUNK_BYTES: u64 = 8 << 20;

/// The most files one drop takes: the first opens, the others are told. A drop of a thousand files makes no thousand reads.
pub const MAX_DROPPED: usize = 8;

/// The most handles to chosen files the page keeps for writing in place: a handle is small, and each is of a file the person chose.
pub const MAX_HANDLES: usize = 16;

/// Which hand-over of each file is the newest. The window gives up on a save the browser does not answer, and the person saves again: the first may still be writing then, and must not end after
/// the second and leave the older drawing in the file. Each hand-over takes a turn, and one that has lost its turn does not finish its write.
#[derive(Debug, Default)]
pub struct Turns {
    last: u64,
    newest: Vec<(PathBuf, u64)>,
}

impl Turns {
    /// A turn for a hand-over of the file at `path`, which ends the turn of any before it. The file that was handed over longest ago is forgotten past [`MAX_HANDLES`].
    pub fn take(&mut self, path: &Path) -> u64 {
        self.last = self.last.wrapping_add(1);
        self.newest.retain(|(known, _)| known != path);
        self.newest.push((path.to_path_buf(), self.last));
        if self.newest.len() > MAX_HANDLES {
            self.newest.remove(0);
        }
        self.last
    }

    /// The window has given up on the hand-over of the file at `path`: its turn ends, as a later hand-over's would end it, and **a late answer of the browser (the permission, the open stream, a refusal)
    /// finds that it is no longer the newest and writes nothing**. The window holds one save of the drawing's file at a time (Save waits for the answer), so the newest hand-over of the path is the one
    /// it gave up on.
    pub fn give_up(&mut self, path: &Path) {
        self.take(path);
    }

    /// Whether no later hand-over of the file at `path` has begun since `turn` was taken. A file that is forgotten has had none that is known of.
    pub fn holds(&self, path: &Path, turn: u64) -> bool {
        self.newest.iter().find(|(known, _)| known == path).is_none_or(|(_, newest)| *newest == turn)
    }
}

/// The longest extension (with its dot) a browser's file chooser accepts in its list of types: a longer one makes the whole request fail.
const MAX_ACCEPT_EXTENSION: usize = 16;

/// The extensions of DiaCraft's own files, of VSDX and OpenDocument drawings, stencils and templates, and of draw.io diagrams (`.drawio` and `.dio`, as the desktop's Open dialog
/// lists them), and the SVG types, which open as a new drawing holding one picture, and scene JSON (`.excalidraw` and `.json`): what `file.open` takes (a test holds this to the engine's own list).
const DRAWING_EXTENSIONS: [&str; 18] = [
    "diacraft",
    "diacraft-template",
    "diacraft-stencil",
    "vsdx",
    "vsdm",
    "vssx",
    "vssm",
    "vstx",
    "vstm",
    "odg",
    "otg",
    "fodg",
    "drawio",
    "dio",
    "svg",
    "svgz",
    "excalidraw",
    "json",
];

/// The extensions of the stencil files `stencil.open` takes.
const STENCIL_EXTENSIONS: [&str; 3] = ["diacraft-stencil", "vssx", "vssm"];

/// The extensions of the pictures `insert.picture` takes (the engine tells a picture by its bytes: these are the usual names).
const PICTURE_EXTENSIONS: [&str; 11] = ["png", "jpg", "jpeg", "gif", "bmp", "tif", "tiff", "emf", "wmf", "svg", "svgz"];

/// The extensions a chooser for `want` lists first (every file can still be chosen: the engine says plainly if it is not what was wanted).
pub fn extensions(want: Want) -> &'static [&'static str] {
    match want {
        Want::Drawing => &DRAWING_EXTENSIONS,
        Want::Stencil => &STENCIL_EXTENSIONS,
        Want::Picture => &PICTURE_EXTENSIONS,
        Want::EmployeeTable => &["csv", "tsv", "txt", "xlsx"],
        Want::DataWorkbook => &["xlsx", "xlsm"],
        Want::DataText => &["csv", "tsv", "txt"],
        Want::DataFile => &["xlsx", "xlsm", "csv", "tsv", "txt"],
    }
}

/// What the chooser for `want` is called.
pub fn description(want: Want) -> &'static str {
    match want {
        Want::Drawing => "Drawings, stencils and templates",
        Want::Stencil => "Stencils",
        Want::Picture => "Pictures",
        Want::EmployeeTable => "Employee tables",
        Want::DataWorkbook => "Excel workbooks",
        Want::DataText => "Text files",
        Want::DataFile => "Workbooks and text files",
    }
}

/// The `accept` of a file input: the extensions with their dots, joined by commas.
pub fn input_accept(want: Want) -> String {
    extensions(want).iter().map(|e| format!(".{e}")).collect::<Vec<_>>().join(",")
}

/// The extensions with their dots that a chooser of the File System Access API may list: those it accepts (a longer one, as `.diacraft-template`, makes the whole call fail, so it is left out of the
/// list; the chooser still lets the person pick any file).
pub fn listable(extensions: &[&str]) -> Vec<String> {
    extensions.iter().map(|e| format!(".{e}")).filter(|e| e.len() <= MAX_ACCEPT_EXTENSION).collect()
}

/// The type a download of a file called `name` is given, by its extension. A drawing is a package or XML the browser has no use for: it is saved, never shown.
pub fn mime_of(name: &str) -> &'static str {
    match std::path::Path::new(name).extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).as_deref() {
        Some("png") => "image/png",
        Some("svg") => "image/svg+xml",
        Some("pdf") => "application/pdf",
        // A shape report written as CSV: the media type the standard registers.
        Some("csv") => "text/csv",
        // A web page DiaCraft wrote; the download attribute saves it, the browser never shows it in place of the app.
        Some("html" | "htm") => "text/html",
        _ => "application/octet-stream",
    }
}

/// The ranges of a file of `size` bytes, a piece each, in order: `(start, end)` with `end` past the last byte, none empty, together all of the file and no byte twice.
pub fn chunks(size: u64) -> impl Iterator<Item = (u64, u64)> {
    let mut start = 0u64;
    std::iter::from_fn(move || {
        if start >= size {
            return None;
        }
        let end = start.saturating_add(CHUNK_BYTES).min(size);
        let piece = (start, end);
        start = end;
        Some(piece)
    })
}

/// The size of a file in bytes, from the number the browser gives (`File.size`, a double): `None` for what no file has (a negative number, a fraction, not a number, more than a page's memory
/// could be indexed with).
pub fn size_of(reported: f64) -> Option<u64> {
    // 2^32 bytes is the most a WebAssembly memory holds, and the most `usize` is on that target.
    if reported.is_finite() && reported >= 0.0 && reported.fract() == 0.0 && reported < 4_294_967_296.0 {
        // The checks above make the cast exact.
        Some(reported as u64)
    } else {
        None
    }
}

/// How a file is called in a message: no folder, escaped, cut short.
pub fn name_in_words(name: &str) -> String {
    shown(name, 64)
}

/// What a person is told of a file that was refused from its size or for want of room: the desktop's words for the kind of trouble, with the file's name.
pub fn refused(name: &str, problem: OpenProblem) -> String {
    refusal_text(&name_in_words(name), problem)
}

/// What a person is told of a file the browser would not give: it could not be read (it was taken away, or changed while it was read).
pub fn unreadable(name: &str) -> String {
    format!("{} could not be read from your computer. It may have been moved, renamed or changed while it was being read.", name_in_words(name))
}

/// What a person is told of a file the page has no room to hold.
pub fn no_room(name: &str) -> String {
    format!("There is not enough memory to open {} in the browser. Close other tabs, or open a smaller file.", name_in_words(name))
}

/// What a person is told when the browser would not show its chooser (`why` is the browser's own words, escaped and cut short).
pub fn no_chooser(why: &str) -> String {
    format!("The browser would not show its file chooser: {}", shown(why, 160))
}

/// The name a download is saved under: the file's name in the engine's memory, which is the name the person gave it.
pub fn download_name(path: &std::path::Path) -> String {
    path.file_name().map_or_else(|| "drawing".to_owned(), |n| n.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pieces_of_a_file_are_all_of_it_in_order_and_none_twice() {
        assert_eq!(chunks(0).count(), 0, "an empty file has no piece");
        assert_eq!(chunks(1).collect::<Vec<_>>(), [(0, 1)]);
        assert_eq!(chunks(CHUNK_BYTES).collect::<Vec<_>>(), [(0, CHUNK_BYTES)]);
        assert_eq!(chunks(CHUNK_BYTES + 1).collect::<Vec<_>>(), [(0, CHUNK_BYTES), (CHUNK_BYTES, CHUNK_BYTES + 1)]);
        for size in [7, CHUNK_BYTES - 1, 3 * CHUNK_BYTES, 3 * CHUNK_BYTES + 5, 4_294_967_295] {
            let mut next = 0;
            for (start, end) in chunks(size) {
                assert_eq!(start, next, "{size}: no gap and no overlap");
                assert!(end > start && end - start <= CHUNK_BYTES, "{size}");
                next = end;
            }
            assert_eq!(next, size, "{size}: all of the file");
        }
        // The last piece of the largest file the page takes does not overflow.
        assert_eq!(chunks(u64::MAX).next(), Some((0, CHUNK_BYTES)));
    }

    #[test]
    fn a_size_the_browser_reports_is_a_whole_number_a_page_can_hold() {
        assert_eq!(size_of(0.0), Some(0));
        assert_eq!(size_of(1234.0), Some(1234));
        assert_eq!(size_of(4_294_967_295.0), Some(4_294_967_295));
        for bad in [-1.0, 0.5, 4_294_967_296.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1e300] {
            assert_eq!(size_of(bad), None, "{bad}");
        }
    }

    /// The extensions a chooser offers are the ones the engine's own commands say they take, so a type added to a command is added here too.
    #[test]
    fn the_choosers_list_what_the_engines_commands_take() {
        let names = |doc: &str, extension: &str| {
            let needle = format!(".{extension}");
            doc.match_indices(&needle).any(|(at, _)| !doc[at + needle.len()..].starts_with(|c: char| c.is_ascii_alphanumeric() || c == '-'))
        };
        let open = diacraft_engine::find_command("file.open").map(|c| c.params).unwrap_or_default();
        for extension in extensions(Want::Drawing) {
            assert!(names(open, extension), ".{extension} is not in the engine's doc of file.open: {open}");
        }
        let stencil = diacraft_engine::find_command("stencil.open").map(|c| c.params).unwrap_or_default();
        for extension in extensions(Want::Stencil) {
            assert!(names(stencil, extension), ".{extension} is not in the engine's doc of stencil.open: {stencil}");
        }
        assert_eq!(extensions(Want::Drawing).len(), 18);
        assert!(extensions(Want::Drawing).contains(&"excalidraw") && extensions(Want::Drawing).contains(&"json"), "scene JSON");
        assert!(extensions(Want::Picture).contains(&"png") && extensions(Want::Picture).contains(&"jpeg"));
        assert!(extensions(Want::Drawing).contains(&"svg") && extensions(Want::Drawing).contains(&"svgz"), "SVG-OPEN");
        assert!(extensions(Want::Picture).contains(&"svg") && extensions(Want::Picture).contains(&"svgz"), "PICTURE-SVG-UI");
    }

    /// The browser's Open accepts draw.io diagrams as the desktop's dialog lists them: `.drawio` and `.dio`, and no `.xml` (owner, 2026-11-26: `file.open` reads
    /// one called anything by its bytes, and a chooser lists only the two). The browser's drop takes any file, so a diagram dropped on the page opens whatever it is called.
    #[test]
    fn the_browsers_open_takes_draw_io_diagrams_by_their_two_types() {
        let drawings = extensions(Want::Drawing);
        assert!(drawings.contains(&"drawio") && drawings.contains(&"dio"), "{drawings:?}");
        assert!(!drawings.contains(&"xml"), "{drawings:?}");
        assert!(
            !extensions(Want::Stencil).contains(&"drawio") && !extensions(Want::Picture).contains(&"drawio"),
            "a diagram is no stencil and no picture"
        );
        let listed = listable(drawings);
        assert!(
            listed.contains(&".drawio".to_owned()) && listed.contains(&".dio".to_owned()),
            "the File System Access API's list takes both: {listed:?}"
        );
        assert!(input_accept(Want::Drawing).contains(",.drawio,.dio"), "{}", input_accept(Want::Drawing));
        assert!(!input_accept(Want::Stencil).contains("drawio") && !input_accept(Want::Picture).contains("dio"));
    }

    /// A data set is read from a workbook or a text file: the Data Selector's two pickers take one kind each, Quick Import's both.
    #[test]
    fn the_pickers_of_a_data_file_take_what_a_data_set_is_read_from() {
        assert_eq!(input_accept(Want::DataWorkbook), ".xlsx,.xlsm");
        assert_eq!(input_accept(Want::DataText), ".csv,.tsv,.txt");
        assert_eq!(input_accept(Want::DataFile), ".xlsx,.xlsm,.csv,.tsv,.txt");
        for want in [Want::DataWorkbook, Want::DataText, Want::DataFile] {
            assert!(want.is_data() && listable(extensions(want)).len() == extensions(want).len(), "{want:?}");
        }
        assert!(!Want::EmployeeTable.is_data() && !Want::Drawing.is_data());
    }

    #[test]
    fn the_accept_list_of_an_input_has_dots_and_commas() {
        assert!(input_accept(Want::Drawing).starts_with(".diacraft,.diacraft-template,"));
        assert!(input_accept(Want::Drawing).ends_with(",.odg,.otg,.fodg,.drawio,.dio,.svg,.svgz,.excalidraw,.json"));
        assert_eq!(input_accept(Want::Stencil), ".diacraft-stencil,.vssx,.vssm");
    }

    #[test]
    fn a_list_for_the_file_system_api_leaves_out_what_it_would_refuse() {
        let all = listable(extensions(Want::Drawing));
        assert!(all.contains(&".diacraft".to_owned()) && all.contains(&".vsdx".to_owned()) && all.contains(&".fodg".to_owned()));
        assert!(!all.iter().any(|e| e.len() > MAX_ACCEPT_EXTENSION), "{all:?}");
        assert!(!all.contains(&".diacraft-template".to_owned()), "18 characters, with the dot");
        assert!(all.iter().all(|e| e.starts_with('.')));
    }

    #[test]
    fn a_download_is_given_the_type_of_its_extension() {
        assert_eq!(mime_of("page.png"), "image/png");
        assert_eq!(mime_of("Page.SVG"), "image/svg+xml");
        assert_eq!(mime_of("print.pdf"), "application/pdf");
        assert_eq!(mime_of("Asset report.CSV"), "text/csv");
        assert_eq!(mime_of("plan.html"), "text/html");
        assert_eq!(mime_of("Plan.HTM"), "text/html");
        for other in ["plan.vsdx", "plan.diacraft", "plan.odg", "plan.drawio", "plan", ""] {
            assert_eq!(mime_of(other), "application/octet-stream", "{other}");
        }
    }

    #[test]
    fn a_refusal_is_the_desktops_words_with_the_files_name_escaped_and_cut_short() {
        assert_eq!(refused("big.vsdx", OpenProblem::TooBig), "big.vsdx is too big to open safely: it holds more than DiaCraft will read.");
        assert_eq!(refused("big.vsdx", OpenProblem::OutOfMemory), "There is not enough memory to open big.vsdx.");
        let hostile = refused(&format!("a\u{1b}[31m{}\u{202e}.vsdx", "x".repeat(500)), OpenProblem::FileTooLarge);
        assert!(!hostile.chars().any(|c| c.is_control() || c == '\u{202e}'), "{hostile:?}");
        assert!(hostile.chars().count() < 120, "{}", hostile.chars().count());
        assert!(unreadable("x.odg").starts_with("x.odg could not be read"));
        assert!(no_room("x.odg").contains("not enough memory"));
        assert!(no_chooser(&"w".repeat(1000)).chars().count() < 260);
    }

    #[test]
    fn a_later_hand_over_of_a_file_ends_the_turn_of_the_one_before_it_and_of_no_other_file() {
        let (plan, other) = (Path::new("/web/1/plan.vsdx"), Path::new("/web/2/plan.vsdx"));
        let mut turns = Turns::default();
        let first = turns.take(plan);
        assert!(turns.holds(plan, first));
        let elsewhere = turns.take(other);
        assert!(turns.holds(plan, first) && turns.holds(other, elsewhere), "two files called alike are two files");
        let second = turns.take(plan);
        assert!(!turns.holds(plan, first), "the save that was given up may not finish over the newer one");
        assert!(turns.holds(plan, second) && turns.holds(other, elsewhere));
    }

    /// The browser's question ("Save changes to ...?") blocks its tab and may be answered long after the window gave up on the save: the answer, whenever it comes, finds the turn ended, so the hand-over
    /// aborts its stream (or never opens it) and no byte reaches the file, whatever was saved to the file since, in this tab or in another.
    #[test]
    fn a_save_the_window_gave_up_on_has_no_turn_left_when_the_browser_answers_late() {
        let plan = Path::new("/web/1/plan.diacraft");
        let mut turns = Turns::default();
        let save = turns.take(plan);
        assert!(turns.holds(plan, save), "within the wait the save goes on");
        turns.give_up(plan);
        assert!(!turns.holds(plan, save), "the late permission finds the save given up: nothing is written");
    }

    #[test]
    fn the_give_up_of_one_file_ends_no_other_files_turn_and_one_that_was_forgotten_is_still_given_up() {
        let (plan, other) = (Path::new("/web/1/plan.diacraft"), Path::new("/web/2/plan.diacraft"));
        let mut turns = Turns::default();
        let given_up = turns.take(plan);
        let kept = turns.take(other);
        turns.give_up(plan);
        assert!(!turns.holds(plan, given_up) && turns.holds(other, kept), "a file called alike is another file");
        // Past the bound a file's turn is forgotten, and a forgotten file holds (nothing newer is known): the give-up still ends it.
        let late = turns.take(Path::new("/web/3/late.diacraft"));
        for n in 0..=MAX_HANDLES {
            turns.take(&PathBuf::from(format!("/web/{}/filler.png", 10 + n)));
        }
        let late_path = Path::new("/web/3/late.diacraft");
        assert!(turns.holds(late_path, late), "forgotten");
        turns.give_up(late_path);
        assert!(!turns.holds(late_path, late), "a file that was forgotten is still given up");
    }

    #[test]
    fn a_save_made_after_the_give_up_has_its_own_turn_and_the_older_one_stays_ended() {
        let plan = Path::new("/web/1/plan.diacraft");
        let mut turns = Turns::default();
        let given_up = turns.take(plan);
        turns.give_up(plan);
        let again = turns.take(plan);
        assert!(turns.holds(plan, again), "the save asked for again goes on");
        assert!(!turns.holds(plan, given_up), "the one that was given up writes nothing, now or later");
        turns.give_up(plan);
        assert!(!turns.holds(plan, again) && !turns.holds(plan, given_up), "a second give-up ends the second save too");
    }

    #[test]
    fn the_turns_kept_are_bounded_and_a_file_that_is_forgotten_still_finishes() {
        let mut turns = Turns::default();
        let path = |n: usize| PathBuf::from(format!("/web/{n}/a.png"));
        let first = turns.take(&path(0));
        for n in 1..1000 {
            turns.take(&path(n));
        }
        assert_eq!(turns.newest.len(), MAX_HANDLES);
        assert!(turns.holds(&path(0), first), "nothing newer is known of it");
    }

    #[test]
    fn a_download_is_called_by_the_name_the_person_gave() {
        assert_eq!(download_name(std::path::Path::new("/web/3/plan.vsdx")), "plan.vsdx");
        assert_eq!(download_name(std::path::Path::new("/")), "drawing");
    }
}
