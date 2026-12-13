//! **Save As, Save and Export of draw.io files**: every page of the drawing, written from the model by `draw::save_drawio`
//! (the mapping, M-OUT), with the summary of what the file cannot hold in the answer's `written`.
//!
//! The routing is `cmd/file.rs`'s (`save_path`: a `.drawio` or `.dio` name is [`super::SavePath::DrawioModel`] for every working file, and a stencil is refused). Here is what else is refused,
//! what the answer says, and what the session is told of the file it now stands on: its form, and nothing of its bytes (NP10), since every save writes it whole from the model.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use diacraft_doc::Document;
use serde_json::{Value, json};

use super::{Drawing, Drawn, Made, Picture, Settle, Why, Writer, draw_page, refused_save, skipped_json};
use crate::across::{Carried, Options, hold::is_macro_part};
use crate::draw::{DrawioOptions, DrawioSave, save_drawio_in_picture, save_drawio_within};
use crate::error::{bad, failed, macros_not_allowed};
use crate::file::{DrawioImage, DrawioState, FileFormat, OpenFile, drawio_extension, write_target};
use crate::session::Restamp;
use crate::{Result, Session, shown};
use diacraft_mxfile::embed::Image;

/// The class of the summary that says an export left the macro project out (M-OUT-WARN).
const MACROS_LEFT_OUT: &str = "drawio_write_macros_left_out";

/// The most characters of the file's name the summary holds.
const NAME_CHARS: usize = 255;

/// Why a drawing with a macro project is not saved as a draw.io file: the words a VSDX type that holds none gives, with the file named.
const NO_MACROS: &str = "this file holds a macro project, which a .drawio file cannot hold; save it as a type that allows macros (.vsdm, .vssm or .vstm) to keep it, \
                         or choose to leave the macros out of the new file";

/// What a save asks for: whether it is a Save As (the name says the type), what it was asked to leave out, and the form a Save As chose.
pub(super) struct Asked {
    pub by_extension: bool,
    pub options: Options,
    pub compressed: bool,
    /// The modified time this save records and writes.
    pub time: Option<Arc<str>>,
}

/// **The first half of a save as a draw.io file**, as the other makers of `make_save` are: the file made in memory, which writes no file and changes no session.
///
/// A drawing that holds a macro project is made only when the caller says to leave it out, and every later save into the file it wrote leaves it out as that Save As did
/// While the drawing keeps it. An embedded object is written as its picture, so `drop_objects` changes nothing. A Save keeps the form of the file.
pub(super) fn make(s: &Session, cmd: &str, path: &Path, target: PathBuf, asked: Asked) -> Result<Made> {
    let crate::session::SaveInputs { doc, source, .. } = s.save_inputs().ok_or_else(|| failed(cmd, "no document open"))?;
    let own = source.as_ref().filter(|f| !asked.by_extension && f.format() == Some(FileFormat::Drawio));
    let left_out = own.map(OpenFile::asked).unwrap_or_default().union(asked.options);
    let macros = macro_parts(&doc);
    if macros > 0 && !left_out.drop_macros {
        return Err(macros_not_allowed(cmd, format!("the drawing could not be saved: {NO_MACROS}")));
    }
    let compressed = match own {
        Some(file) => file.drawio().is_some_and(|state| state.compressed),
        None => asked.compressed,
    };
    // A name that ends in `.drawio.svg` or `.drawio.png` writes the file inside the picture of the first page (W-R14).
    let image = DrawioImage::of_path(&target);
    let variant = image.map_or_else(|| variant_of(&target), DrawioImage::variant);
    let extension = image.map_or_else(|| variant_of(&target), DrawioImage::extension);
    // The file holds the drawing with the time of this save, as the drawing in the session will (W-R2): a save that records none writes the time the drawing holds.
    let written_doc = crate::view::with_modified(Arc::clone(&doc), asked.time.as_ref());
    let mut skipped = None;
    let mut saved = match image {
        None => file_of(cmd, &written_doc, compressed)?,
        Some(image) => {
            let drawn = draw_page(cmd, &written_doc, None, &Drawing::plain(Picture::holding(image)))?;
            skipped = Some(skipped_json(&drawn.exported.skipped));
            image_of(cmd, &written_doc, compressed, image, &drawn.exported.bytes)?
        }
    };
    // A save that leaves the project out says nothing of it, the choice being the caller's: only an export does (M-OUT-WARN).
    saved.written.notes.retain(|note| note.class != MACROS_LEFT_OUT);
    saved.written.name = name_of(path);
    let mut result = json!({
        "bytes": saved.bytes.len(),
        "format": FileFormat::Drawio.word(),
        "variant": variant,
        "kind": "drawing",
        "pages": saved.pages,
        "written": saved.written.to_json(),
        "macros_dropped": macros,
        "dirty": false,
        "carried": Carried::none().to_json(),
        "checked": Value::Null,
        "warnings": [],
        "warning_count": 0,
    });
    if let Some(skipped) = skipped {
        result["skipped"] = Value::Array(skipped);
    }
    let state = DrawioState { compressed, image };
    let settle: Settle = Box::new(move |s, file| {
        let file = file.with_drawio(state).with_extension(Some(extension)).with_asked(left_out);
        let baseline = Document::clone(&doc);
        s.mark_saved(&doc, file, baseline);
    });
    let restamp = (asked.time.is_some() && s.is_as_stamped()).then_some(Restamp::Pending);
    Ok(Made::new(Writer::DrawioModel, FileFormat::Drawio, result, saved.bytes, path, target, settle).records(asked.time, restamp))
}

/// **An export of a draw.io file**: every page, whatever `page` says, as a copy: no undo step, nothing marked saved and no file given to the drawing. The pictures' options are
/// refused, a stencil is refused and a macro project is left out and said. The caller has judged `target` and that it is not the drawing's own file.
pub(super) fn export(s: &Session, cmd: &str, p: &Value, path: &Path, target: &Path, compressed: bool) -> Result<Value> {
    for key in ["dpi", "text", "transparent"] {
        if p.get(key).is_some_and(|value| !value.is_null()) {
            return Err(bad(cmd, format!("`{key}` is for a picture: a .drawio file holds the drawing and not a picture of it")));
        }
    }
    refuse_a_stencil(s, cmd)?;
    let doc = s.document().ok_or_else(|| failed(cmd, "no document open"))?;
    let mut saved = file_of(cmd, doc, compressed)?;
    write_copy(cmd, doc, &mut saved, path, target)?;
    Ok(json!({
        "format": FileFormat::Drawio.word(),
        "variant": variant_of(target),
        "pages": saved.pages,
        "written": saved.written.to_json(),
        "bytes": saved.bytes.len(),
        "skipped": [],
    }))
}

/// **An export of a diagram inside a picture** (W-R14): the picture `drawn` of one page, with every page inside, written as a copy as [`export`] writes one. The caller has judged
/// `target` and the picture's choices, refused a stencil and drawn the page.
pub(super) fn export_image(
    s: &Session,
    cmd: &str,
    path: &Path,
    target: &Path,
    compressed: bool,
    image: DrawioImage,
    drawn: &Drawn<'_>,
) -> Result<Value> {
    let doc = s.document().ok_or_else(|| failed(cmd, "no document open"))?;
    let mut saved = image_of(cmd, doc, compressed, image, &drawn.exported.bytes)?;
    write_copy(cmd, doc, &mut saved, path, target)?;
    Ok(json!({
        "format": FileFormat::Drawio.word(),
        "variant": image.variant(),
        "pages": saved.pages,
        "page": { "id": drawn.page.id, "name": drawn.page.name },
        "width": drawn.exported.width,
        "height": drawn.exported.height,
        "written": saved.written.to_json(),
        "bytes": saved.bytes.len(),
        "skipped": skipped_json(&drawn.exported.skipped),
    }))
}

/// A stencil is not saved as a diagram, in a picture or not.
pub(super) fn refuse_a_stencil(s: &Session, cmd: &str) -> Result<()> {
    if s.source().is_some_and(OpenFile::is_stencil) { Err(refused_save(cmd, Why::StencilToDrawio, true)) } else { Ok(()) }
}

/// The end of an export: the summary says what was left out, a macro project among it, and names the file, which is then written.
fn write_copy(cmd: &str, doc: &Document, saved: &mut DrawioSave, path: &Path, target: &Path) -> Result<()> {
    if macro_parts(doc) > 0 && !saved.written.notes.iter().any(|note| note.class == MACROS_LEFT_OUT) {
        saved.written.note(MACROS_LEFT_OUT, || "the drawing".to_owned());
    }
    saved.written.name = name_of(path);
    write_target(target, &saved.bytes).map_err(|e| failed(cmd, format!("the drawing could not be saved: {e}")))
}

/// The file of every page inside the picture `picture` of one page, in memory, or the writer's refusal in its words (W-R12, W-R14).
fn image_of(cmd: &str, doc: &Document, compressed: bool, image: DrawioImage, picture: &[u8]) -> Result<DrawioSave> {
    let picture = match image {
        DrawioImage::Svg => Image::Svg(picture),
        DrawioImage::Png => Image::Png(picture),
    };
    save_drawio_in_picture(doc, &options(compressed), &crate::file::drawio_caps(), picture).map_err(|problem| problem.into_engine(cmd))
}

fn options(compressed: bool) -> DrawioOptions {
    DrawioOptions { compressed, agent: format!("DiaCraft {}", env!("CARGO_PKG_VERSION")) }
}

/// The file of every page, in memory, or the writer's refusal in its words (W-R12): nothing is written either way.
fn file_of(cmd: &str, doc: &Document, compressed: bool) -> Result<DrawioSave> {
    save_drawio_within(doc, &options(compressed), &crate::file::drawio_caps()).map_err(|problem| problem.into_engine(cmd))
}

/// How many parts of the drawing are a macro project, of either format.
fn macro_parts(doc: &Document) -> usize {
    doc.parts.iter().filter(|part| is_macro_part(part)).count()
}

/// The type of the file `target`: `drawio`, or `dio` for a file named so.
fn variant_of(target: &Path) -> &'static str {
    target.extension().and_then(|extension| extension.to_str()).and_then(drawio_extension).unwrap_or("drawio")
}

/// The name of the file at `path`, as the caller typed it, for the summary.
fn name_of(path: &Path) -> String {
    path.file_name().map(|name| shown(&name.to_string_lossy(), NAME_CHARS)).unwrap_or_default()
}
