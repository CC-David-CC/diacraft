//! The native Open dialog: the desktop's own file chooser, through `rfd` (the portal on Linux, the system's dialog elsewhere), and the message box of a start that failed.
//!
//! The window runs the chooser on a thread of its own (`FilePicker` in the window crate), because it blocks until the person
//! chooses or cancels. This file is the app's alone: the window crate depends on no dialog library, so it builds for the web, where
//! the Open controls stay disabled.

use std::sync::Arc;

use diacraft_ui_egui::DataPickers;
use diacraft_ui_egui::ExportPicker;
use diacraft_ui_egui::FilePicker;
use diacraft_ui_egui::{SavePicker, SaveRequest};

/// The extensions of DiaCraft's own files: a drawing, a template and a stencil. The Open dialog lists them first, as "DiaCraft drawings".
const DIACRAFT_EXTENSIONS: [&str; 3] = ["diacraft", "diacraft-template", "diacraft-stencil"];

/// The extensions of the other formats `file.open` takes: VSDX drawings, stencils and templates, with and without macros, and OpenDocument drawings (`.odg`
/// part 2: opened and saved as they are, and not yet the type a new drawing is saved as; `.fodg`: a flat drawing, one XML document, which Save writes
/// back as a flat file, and which Save As does not offer).
const OTHER_EXTENSIONS: [&str; 9] = ["vsdx", "vsdm", "vssx", "vssm", "vstx", "vstm", "odg", "otg", "fodg"];

/// The extensions of a draw.io diagram: `.drawio` and `.dio` only, as the owner ruled on 2026-11-26. `file.open` reads a diagram by its bytes whatever it is called, a `.xml`
/// that draw.io's export writes among them, so the dialog does not list that name (it would list every XML file there is), and "All files" shows it.
const DRAWIO_EXTENSIONS: [&str; 2] = ["drawio", "dio"];

/// The extensions of an SVG: File, Open of one starts a new drawing holding one picture.
const SVG_EXTENSIONS: [&str; 2] = ["svg", "svgz"];

/// Scene drawings and saved clipboard payloads, recognized by their JSON contents.
const SCENE_EXTENSIONS: [&str; 2] = ["excalidraw", "json"];

/// The filters of the Open dialog, in the order it lists them, the first the one it selects: DiaCraft's own files, then the other formats as they were before 0.2 (named by
/// the product of the VSDX types, as the Save dialog's labels are: owner, 2026-11-23), then draw.io diagrams (the label is the owner's, 2026-11-26, once the terms of the name were read),
/// then SVG, which opens as a new drawing holding one picture, then scene JSON, then every file so a file with another name can be tried (the window says plainly if it is not a drawing).
fn open_filters() -> [(&'static str, &'static [&'static str]); 6] {
    [
        ("DiaCraft drawings", &DIACRAFT_EXTENSIONS),
        ("Visio and OpenDocument drawings, stencils and templates", &OTHER_EXTENSIONS),
        ("draw.io diagrams (*.drawio, *.dio)", &DRAWIO_EXTENSIONS),
        ("SVG drawings (*.svg, *.svgz)", &SVG_EXTENSIONS),
        ("Scene JSON drawings (*.excalidraw, *.json)", &SCENE_EXTENSIONS),
        ("All files", &["*"]),
    ]
}

/// The chooser for File, Open: DiaCraft's own files first ([`open_filters`]).
pub fn open_picker() -> FilePicker {
    Arc::new(|| {
        let mut dialog = rfd::FileDialog::new().set_title("Open a drawing");
        for (label, extensions) in open_filters() {
            dialog = dialog.add_filter(label, extensions);
        }
        dialog.pick_file()
    })
}

/// The chooser for Compare Drawings' Browse: the drawing types File, Open lists, under a title of its own.
pub fn compare_picker() -> FilePicker {
    Arc::new(|| {
        let mut dialog = rfd::FileDialog::new().set_title("Choose the drawing to compare it with");
        for (label, extensions) in open_filters() {
            dialog = dialog.add_filter(label, extensions);
        }
        dialog.pick_file()
    })
}

/// The chooser for the Compare pane's Save Results: a name to start with and CSV as the only kind. A name that comes back without an extension gets `.csv` from the window.
pub fn compare_results_picker() -> ExportPicker {
    Arc::new(|suggestion: String| {
        rfd::FileDialog::new()
            .set_title("Save the changes as a CSV file")
            .set_file_name(suggestion)
            .add_filter("CSV file (.csv)", &["csv"])
            .save_file()
    })
}

/// The extensions of the stencil files `stencil.open` takes.
const STENCIL_EXTENSIONS: [&str; 3] = ["diacraft-stencil", "vssx", "vssm"];

/// The chooser for More Shapes, Open Stencil: the stencil kinds as the filter, DiaCraft's own first, and every file as a second so that a file with another name can be tried
/// (the engine says plainly if it is not a stencil).
pub fn stencil_picker() -> FilePicker {
    Arc::new(|| {
        rfd::FileDialog::new().set_title("Open a stencil").add_filter("Stencils", &STENCIL_EXTENSIONS).add_filter("All files", &["*"]).pick_file()
    })
}

/// The extensions of the pictures `insert.picture` takes: PNG, JPEG, GIF, BMP, TIFF, EMF, WMF, SVG and SVGZ. The engine tells a picture by its bytes and not by its name, so the list is the usual names.
const PICTURE_EXTENSIONS: [&str; 11] = ["png", "jpg", "jpeg", "gif", "bmp", "tif", "tiff", "emf", "wmf", "svg", "svgz"];

/// The chooser for Insert, Pictures: the picture types as the filter, and every file as a second so that a file with another name can be tried (the engine says plainly if it is not a
/// picture).
pub fn picture_picker() -> FilePicker {
    Arc::new(|| {
        rfd::FileDialog::new().set_title("Insert a picture").add_filter("Pictures", &PICTURE_EXTENSIONS).add_filter("All files", &["*"]).pick_file()
    })
}

/// The title of the chooser of the file a hyperlink points at ((c)).
const LINK_FILE_TITLE: &str = "Link to File";

/// The chooser for the Hyperlinks dialog's Local File: every file, with no filter. The window puts the path chosen into the link's address and opens nothing.
pub fn link_file_picker() -> FilePicker {
    Arc::new(|| rfd::FileDialog::new().set_title(LINK_FILE_TITLE).pick_file())
}

/// Choose an employee table for the Organization Chart wizard.
pub fn employee_picker() -> FilePicker {
    Arc::new(|| rfd::FileDialog::new().set_title("Import employee data").add_filter("Employee tables", &["csv", "tsv", "txt", "xlsx"]).pick_file())
}

/// The choosers of the file a data set is read from (Data, External Data): the Data Selector asks for a workbook or a text file, Quick Import for either.
/// The older workbook types are not listed: DiaCraft does not read them, and the engine says so when one is chosen from All files.
pub fn data_pickers() -> DataPickers {
    DataPickers {
        workbook: data_picker("Choose a workbook", "Excel workbooks (.xlsx, .xlsm)", &["xlsx", "xlsm"]),
        text: data_picker("Choose a text file", "Text files (.csv, .tsv, .txt)", &["csv", "tsv", "txt"]),
        any: data_picker("Choose the file to import", "Workbooks and text files", &["xlsx", "xlsm", "csv", "tsv", "txt"]),
    }
}

fn data_picker(title: &'static str, kinds: &'static str, extensions: &'static [&'static str]) -> FilePicker {
    Arc::new(move || rfd::FileDialog::new().set_title(title).add_filter(kinds, extensions).add_filter("All files", &["*"]).pick_file())
}

/// The extensions a Save kind's filter lists: its own, and, for the diagram inside a picture that the name `suggested` ends as, the picture's too: the XDG portal's fallback that
/// sets the chosen type's extension replaces the last part of a name whose extension the filter does not list, which would give `flow.drawio.drawio.svg`.
fn filter_extensions<'a>(suggested: &str, extension: &'a str) -> Vec<&'a str> {
    match extension.rsplit_once('.') {
        Some((_, last)) if suggested.to_ascii_lowercase().ends_with(&format!(".{extension}")) => vec![extension, last],
        _ => vec![extension],
    }
}

/// The chooser for File, Save As: a name to start with (the drawing's) and the kinds of file the window asks it to offer, **the drawing's own first** (the dialog selects its
/// first kind). Which kinds, and in what order, is the window's request ([`SaveRequest`]): it asks the engine which saves are written, and this keeps no list of its own.
/// **The dialog keeps the name's extension in step with the kind chosen** (`rfd` is pinned to the fork that does this on each system, in `[patch.crates-io]`): the name starts with
/// the first kind's extension, so that is the one the dialog selects, and choosing another kind changes it to that kind's, unless the person typed an extension of their own. A name that
/// still comes back without an extension (a dialog that does not set one, such as the zenity fallback on Linux) gets the drawing's own type from the window.
pub fn save_picker() -> SavePicker {
    Arc::new(|request: SaveRequest| {
        let mut dialog = rfd::FileDialog::new().set_title("Save the drawing").set_file_name(request.name.as_str());
        // The drawing made of a diagram has no file: the dialog starts in the folder the diagram came from.
        if let Some(directory) = &request.directory {
            dialog = dialog.set_directory(directory);
        }
        for kind in &request.kinds {
            dialog = dialog.add_filter(kind.label, &filter_extensions(&request.name, kind.extension));
        }
        dialog.save_file()
    })
}

/// The title of the Export dialog: it writes a picture of a page or a copy of the drawing.
const EXPORT_TITLE: &str = "Export";

/// The filters of the Export dialog, in the order it lists them: the three pictures of a page, a web page of the whole drawing (`.htm` is its other name), then a diagram of
/// the whole drawing, alone and inside a picture of a page (the label is the owner's).
const EXPORT_FILTERS: [(&str, &[&str]); 7] = [
    ("PNG image (.png)", &["png"]),
    ("SVG drawing (.svg)", &["svg"]),
    ("PDF document (.pdf)", &["pdf"]),
    ("Web page (.html)", &["html", "htm"]),
    ("draw.io diagram (.drawio)", &["drawio"]),
    ("draw.io diagram in an SVG image (.drawio.svg)", &["drawio.svg"]),
    ("draw.io diagram in a PNG image (.drawio.png)", &["drawio.png"]),
];

/// The chooser for File, Export: a name to start with (the drawing's, as a PNG) and the kinds the engine writes as the filters ([`EXPORT_FILTERS`]). As in [`save_picker`], the dialog gives the name
/// the extension of the kind chosen; a name that comes back without an extension gets `.png` from the window, and one with another extension is told so in words.
pub fn export_picker() -> ExportPicker {
    Arc::new(|suggestion: String| {
        let mut dialog = rfd::FileDialog::new().set_title(EXPORT_TITLE).set_file_name(suggestion);
        for (label, extensions) in EXPORT_FILTERS {
            dialog = dialog.add_filter(label, extensions);
        }
        dialog.save_file()
    })
}

/// The chooser for the Run Report step's Browse: a name to start with (the report's, with `.csv`) and CSV as the only kind. A name that comes back with no type
/// gets `.csv` from the window, and one with another type is told so in words.
pub fn csv_picker() -> ExportPicker {
    Arc::new(|suggestion: String| {
        rfd::FileDialog::new().set_title("Save report as").set_file_name(suggestion).add_filter("CSV file (.csv)", &["csv"]).save_file()
    })
}

/// The chooser for the Print view's Save as PDF: a name to start with (the drawing's, as a PDF) and PDF as the only kind. A name that comes back without an
/// extension gets `.pdf` from the window; one with another extension is told so in words.
pub fn print_pdf_picker() -> ExportPicker {
    Arc::new(|suggestion: String| {
        rfd::FileDialog::new()
            .set_title("Save what would be printed as a PDF")
            .set_file_name(suggestion)
            .add_filter("PDF document (.pdf)", &["pdf"])
            .save_file()
    })
}

/// The message box of a start that failed (`failure`): the system's own (`rfd`: `MessageBoxW` on Windows, an alert on macOS, zenity on Linux), with an error icon and one OK button.
/// It waits until the person closes it. Where the system has no way to show it (Linux with no zenity) it shows nothing: the log and standard error have the text.
pub fn failure_box(title: &str, body: &str) {
    // The answer of a box with one button says nothing; there is nobody to tell if it could not be shown.
    let _ = rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title(title)
        .set_description(body)
        .set_buttons(rfd::MessageButtons::Ok)
        .show();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether the params doc of a command names the type `.extension` as a whole word (`.diacraft` is not found in `.diacraft-stencil`, and `.vss` in `.vssx`).
    fn names(doc: &str, extension: &str) -> bool {
        let needle = format!(".{extension}");
        doc.match_indices(&needle).any(|(at, _)| !doc[at + needle.len()..].starts_with(|c: char| c.is_ascii_alphanumeric() || c == '-'))
    }

    #[test]
    fn the_filter_names_exactly_the_extensions_file_open_takes() {
        // The engine's command lists them in its parameter doc; a change in one must be a change in both.
        let command = diacraft_engine::find_command("file.open").map(|c| c.params).unwrap_or_default();
        let filters = open_filters();
        let listed: Vec<&str> = filters.iter().flat_map(|(_, extensions)| extensions.iter().copied()).filter(|e| *e != "*").collect();
        for extension in &listed {
            assert!(names(command, extension), ".{extension} is not in the engine's doc of file.open: {command}");
        }
        // The two types of a draw.io diagram are listed and the engine's doc names them; `.xml`, which `file.open` reads by its bytes, is not listed (owner, 2026-11-26).
        for extension in ["drawio", "dio"] {
            assert!(listed.contains(&extension), ".{extension} is in the Open dialog");
        }
        assert!(!listed.contains(&"xml"), "the dialog lists only .drawio and .dio of the draw.io types");
        assert!(command.contains("a .xml among them"), "the engine's doc says a .xml opens by its bytes: {command}");
        assert!(OTHER_EXTENSIONS.contains(&"odg"), "the Open filter accepts an .odg");
        assert!(OTHER_EXTENSIONS.contains(&"otg"), "and an .otg, the drawing template: the engine opens it, and the dialog must list it");
        assert!(OTHER_EXTENSIONS.contains(&"fodg"), "and a flat .fodg, which the engine opens by what the file is");
    }

    /// The Open dialog lists "DiaCraft drawings" first (the filter it selects), with the three types of DiaCraft's own format, then the formats as they were,
    /// then draw.io diagrams, then every file; and between them the filters hold every type `file.open` takes, none twice.
    #[test]
    fn the_open_filter_lists_diacraft_drawings_first() {
        let filters = open_filters();
        assert_eq!(filters.len(), 6, "DiaCraft's own, the other formats, draw.io diagrams, SVG, scene JSON drawings, and every file");
        assert_eq!(filters[0], ("DiaCraft drawings", &["diacraft", "diacraft-template", "diacraft-stencil"][..]));
        assert_eq!(
            filters[1].1,
            ["vsdx", "vsdm", "vssx", "vssm", "vstx", "vstm", "odg", "otg", "fodg"],
            "the formats as today, and the OpenDocument template"
        );
        // The owner, 2026-11-23: the filter names the VSDX types by their product, as the Save dialog's labels do.
        assert_eq!(filters[1].0, "Visio and OpenDocument drawings, stencils and templates");
        // The owner, 2026-11-26 (done, Q1 settled): the label and its two types, between the other formats and "All files".
        assert_eq!(filters.get(2), Some(&("draw.io diagrams (*.drawio, *.dio)", &["drawio", "dio"][..])), "draw.io diagrams: those two types only");
        assert_eq!(filters.get(3), Some(&("SVG drawings (*.svg, *.svgz)", &["svg", "svgz"][..])), "SVG in a filter of its own");
        assert_eq!(filters.get(4), Some(&("Scene JSON drawings (*.excalidraw, *.json)", &["excalidraw", "json"][..])));
        assert_eq!(filters.get(5), Some(&("All files", &["*"][..])), "and every file last");
        let mut listed: Vec<&str> = filters.iter().take(5).flat_map(|(_, extensions)| extensions.iter().copied()).collect();
        let count = listed.len();
        listed.sort_unstable();
        listed.dedup();
        assert_eq!(listed.len(), count, "no type is in two filters");
        assert_eq!(
            count, 18,
            "the three of DiaCraft's own, the nine of the other formats, the two of draw.io, the two of SVG and the two of scene JSON"
        );
    }

    /// The Open Stencil dialog takes DiaCraft's stencil beside the VSDX ones, and these are exactly the types `stencil.open` takes.
    #[test]
    fn the_stencil_filter_names_exactly_the_extensions_stencil_open_takes() {
        let command = diacraft_engine::find_command("stencil.open").map(|c| c.params).unwrap_or_default();
        for extension in STENCIL_EXTENSIONS {
            assert!(names(command, extension), ".{extension} is not in the engine's doc of stencil.open: {command}");
        }
        assert_eq!(STENCIL_EXTENSIONS[0], "diacraft-stencil", "DiaCraft's own first");
    }

    /// The Insert Pictures dialog lists the formats the engine takes, by their usual extensions, and the engine's own doc names each of them.
    #[test]
    fn the_picture_filter_names_the_formats_insert_picture_takes() {
        let command = diacraft_engine::find_command("insert.picture").map(|c| c.params).unwrap_or_default();
        for (format, extensions) in [
            ("PNG", &["png"][..]),
            ("JPEG", &["jpg", "jpeg"]),
            ("GIF", &["gif"]),
            ("BMP", &["bmp"]),
            ("TIFF", &["tif", "tiff"]),
            ("EMF", &["emf"]),
            ("WMF", &["wmf"]),
            ("SVG", &["svg"]),
            ("SVGZ", &["svgz"]),
        ] {
            assert!(command.contains(format), "{format} is not in the engine's doc of insert.picture: {command}");
            assert!(extensions.iter().all(|e| PICTURE_EXTENSIONS.contains(e)), "{format}");
        }
        assert_eq!(PICTURE_EXTENSIONS.len(), 11);
    }

    /// The Export dialog is called "Export" and lists the diagram type after PNG, SVG and PDF; each of its extensions is one the engine's `file.export` takes.
    #[test]
    fn the_export_filters_list_the_diagram_after_the_pictures() {
        assert_eq!(EXPORT_TITLE, "Export");
        let extensions: Vec<&str> = EXPORT_FILTERS.iter().flat_map(|(_, e)| e.iter().copied()).collect();
        assert_eq!(extensions, ["png", "svg", "pdf", "html", "htm", "drawio", "drawio.svg", "drawio.png"]);
        assert_eq!(EXPORT_FILTERS.get(3).map(|f| f.0), Some("Web page (.html)"));
        assert_eq!(EXPORT_FILTERS.get(4).map(|f| f.0), Some("draw.io diagram (.drawio)")); // brand-ok: a test names the label to hold it
        assert_eq!(EXPORT_FILTERS.get(5).map(|f| f.0), Some("draw.io diagram in an SVG image (.drawio.svg)")); // brand-ok: a test names the label to hold it
        assert_eq!(EXPORT_FILTERS.get(6).map(|f| f.0), Some("draw.io diagram in a PNG image (.drawio.png)")); // brand-ok: a test names the label to hold it
        let command = diacraft_engine::find_command("file.export").map(|c| c.params).unwrap_or_default();
        for extension in extensions {
            assert!(names(command, extension), ".{extension} is not in the engine's doc of file.export: {command}");
        }
    }

    /// The XDG portal's fallback replaces the last part of a name whose extension the chosen filter does not list: the filter of the kind the name starts as lists the picture's own too.
    #[test]
    fn the_filter_of_the_kind_an_images_name_starts_as_lists_the_pictures_extension() {
        assert_eq!(filter_extensions("flow.drawio.svg", "drawio.svg"), ["drawio.svg", "svg"]);
        assert_eq!(filter_extensions("FLOW.DRAWIO.PNG", "drawio.png"), ["drawio.png", "png"]);
        assert_eq!(filter_extensions("flow.drawio.svg", "drawio.png"), ["drawio.png"]);
        assert_eq!(filter_extensions("flow.diacraft", "drawio.svg"), ["drawio.svg"]);
        assert_eq!(filter_extensions("flow.diacraft", "diacraft"), ["diacraft"]);
        assert_eq!(filter_extensions("a.drawio", "drawio"), ["drawio"]);
    }

    /// The words check themselves: a type is found as a whole word only.
    #[test]
    fn a_type_is_found_as_a_whole_word_only() {
        assert!(names("opens .diacraft-stencil or .vssx", "vssx"));
        assert!(!names("opens .diacraft-stencil", "diacraft"), "`.diacraft` is not `.diacraft-stencil`");
        assert!(names("opens .diacraft, .vsdx", "diacraft"));
        assert!(!names("opens .vssx", "vss"));
        assert!(names("a drawing (.vsdx)", "vsdx"));
    }
}
