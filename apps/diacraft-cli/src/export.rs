//! `diacraft-cli export`: one page of a drawing as a PNG, an SVG or a PDF, or every page as one web page (`.html`).
//!
//! **The drawing is read as `file.open` reads it** (`diacraft_engine::file::read_file`, then the reader of the format), so a file that cannot
//! be opened is the same error in words, with the kind of trouble and never the path. **The page is drawn as the window draws it**, through
//! `diacraft_render`'s walk, so what the export leaves out or draws by a stand-in is the window's own list, printed.
//!
//! **Where it writes.** Exactly where `--out` says: this command line has no granted folders (the automation roots of gaps A2 are `mcp`'s and the
//! control channel's: they keep the engine's `file.export` and the MCP tools, which write for a client that was not the one who typed the path, to the folders a person grants). The file is written whole
//! or not at all (`craft_atomic`: a temporary file beside it, then a rename), so a failure leaves any file that was there as it was, and
//! `--out` is never the drawing itself.
//!
//! **`convert` to a picture type** goes through this path: [`make`] is the read, the draw and the write, and `convert` adds the type of the drawing to the line.

use std::path::Path;

use craft_atomic::atomic_write;
use diacraft_color::Rgba;
use diacraft_engine::file::read_file;
use diacraft_engine::shown;
use diacraft_engine::webpage::{self, Failure as Failure_, Pick, Request};
use diacraft_pdf::PdfOptions;
use diacraft_render::export::{ExportError, Exported, TextMode, export_png};
use diacraft_render::{Parallel, Renderer, default_threads};
use diacraft_svg::SvgOptions;
use diacraft_vsdx::Limits;
use serde_json::{Value, json};

use crate::args::{ExportArgs, Format};
use crate::{Failure, write_answer};

/// Bytes a file may hold beyond what a package may inflate to, as the container's own overhead (as `file.open` has it).
const FILE_SLACK: u64 = 64 * 1024 * 1024;

/// The most characters of a message from the drawing that is repeated.
const MOST_SHOWN: usize = 300;

/// The pixels to the inch of a PNG when `--dpi` is not given.
const DEFAULT_DPI: f64 = 96.0;

pub fn run(args: ExportArgs) -> Result<(), Failure> {
    let (line, _input) = make(&args)?;
    write_answer(&line)
}

/// Reads the drawing, draws the page and writes the picture (`export` and `convert` to a picture type): the line `export` prints, and the type of the drawing that was read, as `file.open` names it
/// (`vsdx`, `diacraft-stencil`, `odg`...; `None` for a package that is none of the six VSDX types).
pub fn make(args: &ExportArgs) -> Result<(Value, Option<&'static str>), Failure> {
    let limits = Limits::default();
    let max = limits.opc.max_package_bytes.saturating_add(FILE_SLACK);
    let bytes = read_file(Path::new(&args.file), max).map_err(|e| Failure::Message(format!("cannot read the drawing: {e}")))?;
    let cannot = |e: &dyn std::fmt::Display| Failure::Message(format!("cannot open the drawing: {}", shown(&e.to_string(), MOST_SHOWN)));
    // The file's own bytes decide, as for `file.open`, and in its order: a `.diacraft` file is read by its own reader (within what the process leaves of the memory budget), then an
    // OpenDocument drawing, then a draw.io file (finished as `file.open` finishes it), then a scene JSON file (finished the same way), then an SVG or SVGZ (the new drawing `file.open` makes of it), then a VSDX package.
    let name = Path::new(&args.file).file_name().and_then(|n| n.to_str()).unwrap_or_default();
    let mut scene_imported = None;
    let (mut doc, input) = if diacraft_engine::nativefile::sniff(&bytes).is_some() {
        let limits = diacraft_engine::nativefile::Limits::beside(diacraft_engine::memory::held());
        let read = diacraft_engine::nativefile::read_native(&bytes, &limits).map_err(|e| cannot(&e))?;
        (read.doc, Some(diacraft_engine::nativefile::variant_word(read.opened.kind)))
    } else if diacraft_odg::sniff(&bytes).is_some() {
        let (doc, _report) = diacraft_engine::odgfile::read_odg(&bytes, &diacraft_odg::Limits::default()).map_err(|e| cannot(&e))?;
        (doc, Some("odg"))
    } else if let Some((doc, _imported)) = diacraft_engine::drawiofile::read_unattended(&bytes, name).map_err(|e| cannot(&e))? {
        (doc, Some("drawio"))
    } else if let Some((doc, imported)) = diacraft_engine::scenejsonfile::read_unattended(&bytes, name).map_err(|e| cannot(&e))? {
        scene_imported = Some(imported);
        (doc, Some("excalidraw"))
    } else if let Some(doc) = diacraft_engine::svgfile::read_unattended(&bytes, name).map_err(|e| cannot(&e))? {
        (doc, Some("svg"))
    } else {
        let (doc, report) = diacraft_vsdx::read(&bytes, &limits).map_err(|e| cannot(&e))?;
        (doc, report.variant.map(|variant| variant.extension()))
    };
    drop(bytes);
    // An SVG or WebP picture is drawn through the PNG that stands for it, which a session makes at its open.
    diacraft_engine::draw_stand_ins(&mut doc);
    // A web page is every page, not one: its own path.
    if args.format == Format::Html {
        refuse_the_drawing_itself(&args.file, &args.out)?;
        return make_web_page(args, &doc).map(|line| (line, input));
    }
    let count = doc.pages.len();
    // `--page N` is the page's number (public issue #19): the foreground pages first, in the order the file lists them, then the background pages, as the tabs show them and
    // `document.inspect` lists them. A file lists its background pages first, so the place in the file's list would draw the frame for `--page 1`. A page not asked for is page 1, the first
    // that is not a background: the picture of a drawing is not the picture of its frame.
    let page = doc.page_numbered(args.page.unwrap_or(1)).ok_or_else(|| {
        let pages = if count == 1 { "1 page".to_owned() } else { format!("{count} pages") };
        Failure::Message(format!("the drawing has {pages}: there is no page {}", args.page.unwrap_or(1)))
    })?;
    refuse_the_drawing_itself(&args.file, &args.out)?;

    let paper = (!args.transparent).then_some(Rgba::WHITE);
    let text = if args.outlines { TextMode::AsOutlines } else { TextMode::AsText };
    let title = Some(page.name.to_string());
    // The faces `main` read once for the run (the machine's first, as the window does, or the bundled ones with `--bundled-fonts`): the same
    // database the engine's commits measure in, so that text is laid out in the faces a block was sized in.
    let mut renderer = Renderer::with_shared_fonts(diacraft_engine::measure::renderer_fonts());
    renderer.set_paper(paper);
    // A PNG is drawn on the machine's cores less one (`DIACRAFT_THREADS` says otherwise); the picture is the same bytes at any count.
    renderer.set_parallel(Parallel::with_threads(default_threads()));
    let made: Result<Exported, ExportError> = match args.format {
        Format::Png => export_png(&mut renderer, &doc, page.id, args.dpi.unwrap_or(DEFAULT_DPI)),
        Format::Svg => diacraft_svg::export_page(&mut renderer, &doc, page.id, &SvgOptions { paper, text, title, ..SvgOptions::default() }),
        Format::Pdf => diacraft_pdf::export_page(&mut renderer, &doc, page.id, &PdfOptions { paper, text, title, ..PdfOptions::default() }),
        // A web page is made above, by its own path: every page, not one.
        Format::Html => Err(ExportError::Encode("a web page is not the picture of one page".to_owned())),
    };
    let exported = made.map_err(|e| Failure::Message(e.to_string()))?;
    atomic_write(Path::new(&args.out), &exported.bytes).map_err(|e| Failure::Message(format!("cannot write the file: {}", describe(&e))))?;

    let skipped: Vec<Value> =
        exported.skipped.iter().map(|s| json!({"kind": format!("{:?}", s.kind), "count": s.count, "first": shown(&s.first, MOST_SHOWN)})).collect();
    let mut line = json!({
        "out": args.out,
        "format": args.format.name(),
        "page": {"id": page.id, "name": shown(&page.name, MOST_SHOWN)},
        "width": exported.width,
        "height": exported.height,
        "bytes": exported.bytes.len(),
        "skipped": skipped,
    });
    if let Some(imported) = scene_imported {
        line["imported"] = imported.to_json();
    }
    Ok((line, input))
}

/// The web page of the drawing (`--out x.html`): every page that is not a background, or the one `--page N` counts, as `file.export` writes it (`diacraft_engine::webpage`, which both
/// call), written whole or not at all. The line is `file.export`'s answer for a web page: `{out, format, bytes, pages, links, data_rows, data_rows_left_out, skipped}`.
fn make_web_page(args: &ExportArgs, doc: &diacraft_doc::Document) -> Result<Value, Failure> {
    let text = if args.outlines { TextMode::AsOutlines } else { TextMode::AsText };
    let one: Vec<u32>;
    let pick = match args.page {
        None => Pick::All,
        Some(number) => {
            let count = doc.pages.len();
            let page = doc.page_numbered(number).ok_or_else(|| {
                let pages = if count == 1 { "1 page".to_owned() } else { format!("{count} pages") };
                Failure::Message(format!("the drawing has {pages}: there is no page {number}"))
            })?;
            one = vec![page.id];
            Pick::Only(&one)
        }
    };
    let said = |failure: Failure_| match failure {
        Failure_::Bad(msg) | Failure_::Failed(msg) => Failure::Message(shown(&msg, MOST_SHOWN)),
    };
    let chosen = webpage::pick_pages(doc, pick).map_err(said)?;
    let first = chosen.first().map(|(_, name)| name.as_str()).unwrap_or_default();
    let title = webpage::default_title(Some(Path::new(&args.file)), doc, first);
    // The faces `main` read once for the run, as the pictures draw in them.
    let mut renderer = Renderer::with_shared_fonts(diacraft_engine::measure::renderer_fonts());
    renderer.set_parallel(Parallel::with_threads(default_threads()));
    let made = webpage::make(doc, &mut renderer, &Request { pick, title: &title, details: true, text }).map_err(said)?;
    atomic_write(Path::new(&args.out), &made.bytes).map_err(|e| Failure::Message(format!("cannot write the file: {}", describe(&e))))?;
    let pages: Vec<Value> = made.pages.iter().map(|(id, name)| json!({"id": id, "name": shown(name, MOST_SHOWN)})).collect();
    let skipped: Vec<Value> =
        made.skipped.iter().map(|s| json!({"kind": format!("{:?}", s.kind), "count": s.count, "first": shown(&s.first, MOST_SHOWN)})).collect();
    Ok(json!({
        "out": args.out,
        "format": "html",
        "bytes": made.bytes.len(),
        "pages": pages,
        "links": {"written": made.links_written, "refused": made.links_refused},
        "data_rows": made.data_rows,
        "data_rows_left_out": made.data_rows_left_out,
        "skipped": skipped,
    }))
}

/// `out` must not be the drawing `file`: writing over it would replace a drawing with a picture of itself, or with a copy of itself that nothing asked for. The two are the same when
/// they are one file by their real paths, so a link to the drawing, and another spelling of its path, are caught. (A second name for the one file that is no link, a hard link, is not the same
/// path: a write goes to a new file beside the target and is renamed over it, which replaces that name and not the file the drawing is.)
pub fn refuse_the_drawing_itself(file: &str, out: &str) -> Result<(), Failure> {
    let same = match (std::fs::canonicalize(file), std::fs::canonicalize(out)) {
        (Ok(a), Ok(b)) => a == b,
        // The output is not there yet, so it is not the drawing.
        _ => false,
    };
    if same { Err(Failure::Message("--out is the drawing itself: it would be written over".to_owned())) } else { Ok(()) }
}

/// What the system said, as words: its kind, and not its text, which carries the path.
fn describe(error: &std::io::Error) -> &'static str {
    match error.kind() {
        std::io::ErrorKind::NotFound => "a folder in the path is not there",
        std::io::ErrorKind::PermissionDenied => "permission was refused",
        std::io::ErrorKind::IsADirectory => "the path is a folder",
        std::io::ErrorKind::StorageFull => "the disk is full",
        _ => "the system refused",
    }
}
