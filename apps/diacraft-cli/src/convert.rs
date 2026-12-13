//! `diacraft-cli convert FILE --out PATH`: a drawing from one type to another.
//!
//! **The type written is the extension of `--out`, in any case.** It is a picture (`.png`, `.svg`, `.pdf`) or a drawing type: DiaCraft's own three (`.diacraft`,
//! `.diacraft-stencil`, `.diacraft-template`), the six of a VSDX package, the OpenDocument drawing and drawing template (`.odg`, `.otg`) and a draw.io file (`.drawio`, with `.dio` its other name).
//! [`drawing_types`] is that list, and it is made from what the formats' own crates and the engine name (`diacraft_engine::odgfile::SAVE_TYPES`, `diacraft_engine::file::DRAWIO_SAVE_TYPES`), not typed here. Which of them the engine writes **for the drawing at hand** is the engine's to say, and it says it when it is asked to write
//! (`Session::save_as_allows` is the same table asked without writing: the tests hold this list to it).
//!
//! **A drawing type is a Save As.** The input is opened by `file.open` and written by `file.save_as`, run through the registry as `run` runs them, so every refusal, every warning and the
//! way the file is written are the engine's own: the file is made whole in memory, goes to a temporary file beside the target, and is renamed over it, a link at the target is refused unless
//! it leads to the drawing's own file, and the words of a refusal are the engine's (a stencil is never saved as an `.odg`; a macro project is not written into a VSDX type that allows none). **A save across the
//! VSDX and OpenDocument formats is written**: `--drop-macros` and `--drop-objects` are the engine's options of the same names, passed through, and the line's `carried` is the save result's field. **A template is converted as the
//! file itself** (`edit_template`, as `roundtrip` opens one): a convert is about the file, not about a new drawing made from it. The command makes no edit and writes nothing of its own.
//! What it adds is the one rule a Save As does not have: **`--out` is never the input** (a link to it, or another spelling of its path, is caught too), since a Save As over a drawing's own file is a
//! Save, and a convert never writes its input.
//!
//! **A picture type goes through [`export`]'s own path** and its options (`--page`, `--dpi`, `--text`, `--transparent`, `--bundled-fonts`): the bytes are the ones `export` writes.
//!
//! **The line** is one JSON object: `in` (the type of the input: the type `file.open` says it is, told by its bytes and not its name), `out` (the path as given), `format` (the type written)
//! and `bytes`. For a drawing, the save's own counts follow: `variant`, `macros_dropped`, `parts` (`kept`, `rewritten`, `added`, `removed`: a VSDX save counts parts, any other is `null`), `copied`
//! (the entries of a `.diacraft` package copied as they were: any other save is `null`), `carried` (what the file carries) and `checked` (what the check after the save found: the file read back and compared
//! with the drawing, `{done, classes: [{class, words, count}], as_values, reason}`, or `null` for a save that is not through a model writer), `warning_count` and `warnings`, each `{class, words}` (the class word `roundtrip` tells it by, and what changed and where). For a picture, `export`'s
//! own fields follow.
//!
//! **A draw.io file** is written plain, or compressed with `--compressed`, and after its line the sentences of what the file could not keep go to standard error, one a line, in the engine's words (`drawiofile::written::words`).
//!
//! **Exit status** is `export`'s: a mistake in the line (no `--out`, a type that is not written, an option for another type) is 2 and nothing ran; an input that cannot be opened, a refusal of the
//! engine, a page the drawing lacks and a file that cannot be written are 1, named on standard error and never with the path.

use std::path::Path;

use diacraft_engine::drawiofile::written::{self, Written};
use diacraft_engine::file::{DRAWIO_OTHER_TYPE, DRAWIO_SAVE_TYPES, DrawioImage};
use diacraft_engine::{EngineError, nativefile, shown};
use diacraft_vsdx::{Kind, Variant};
use serde_json::{Value, json};

use crate::args::{ConvertArgs, ConvertTo};
use crate::{Failure, export, say, warning_class, write_answer};

/// The most characters of the engine's words an error repeats: a refusal of a save is a sentence and a way out, and is not cut short of it.
const MOST_WORDS: usize = 1_000;

/// Every type a drawing is written as, by the extension that names it (lower case, no dot), in the order the help lists them: the three kinds of `.diacraft` file (the formats' own words, `nativefile`),
/// the six types of a VSDX package (each kind with and without macros, `diacraft_vsdx::Variant`), the OpenDocument drawing and template, `.odg` and `.otg` (the engine's own list,
/// `diacraft_engine::odgfile::SAVE_TYPES`), and a draw.io file (`diacraft_engine::file::DRAWIO_SAVE_TYPES`).
pub fn drawing_types() -> Vec<&'static str> {
    let mut types: Vec<&'static str> = nativefile::Kind::ALL.into_iter().map(nativefile::variant_word).collect();
    for kind in [Kind::Drawing, Kind::Stencil, Kind::Template] {
        for macro_enabled in [false, true] {
            types.push(Variant { kind, macro_enabled }.extension());
        }
    }
    types.extend(diacraft_engine::odgfile::SAVE_TYPES);
    types.extend(DRAWIO_SAVE_TYPES);
    types
}

/// Whether `extension` (a type [`drawing_type`] gives) is a draw.io file's, inside a picture or not.
pub fn is_drawio(extension: &str) -> bool {
    DRAWIO_SAVE_TYPES.contains(&extension) || extension == DRAWIO_OTHER_TYPE || DrawioImage::of_extension(extension).is_some()
}

/// The drawing type the extension of `path` names, in any case: `None` for any other (a picture type among them). `.dio`, the other name of a `.drawio` file, is taken here and listed no
/// where, and a name ending in `.drawio.svg` or `.drawio.png` is a diagram inside that picture (`drawio.svg`, `drawio.png`) and not the picture.
pub fn drawing_type(path: &str) -> Option<&'static str> {
    if let Some(image) = DrawioImage::of_path(Path::new(path)) {
        return Some(image.extension());
    }
    let extension = Path::new(path).extension()?.to_str()?;
    drawing_types().into_iter().chain([DRAWIO_OTHER_TYPE]).find(|name| name.eq_ignore_ascii_case(extension))
}

/// The types written, as a sentence names them: `.diacraft, .vsdx, ... .pdf`, with the last joined by `or`, for the words of a mistake in the line.
pub fn type_words() -> String {
    let mut names: Vec<String> = drawing_types().into_iter().chain(["png", "svg", "pdf"]).map(|name| format!(".{name}")).collect();
    match names.pop() {
        Some(last) => format!("{} or {last}", names.join(", ")),
        None => String::new(),
    }
}

pub fn run(args: ConvertArgs) -> Result<(), Failure> {
    let (line, said) = match args.to {
        ConvertTo::Picture(picture) => {
            let (mut line, input) = export::make(&picture)?;
            line["in"] = json!(input);
            (line, Vec::new())
        }
        ConvertTo::Drawing(extension) => drawing(&args.file, &args.out, extension, (args.drop_macros, args.drop_objects, args.compressed))?,
    };
    write_answer(&line)?;
    for sentence in said {
        say(std::io::stderr(), &format!("{sentence}\n"));
    }
    Ok(())
}

/// The words of an engine error as a person is given them: its own, and not the command's name round them. A bug (`Internal`) is told whole, with the request to report it.
pub(crate) fn engine_words(error: &EngineError) -> String {
    match error {
        EngineError::BadParams { msg, .. }
        | EngineError::Failed { msg, .. }
        | EngineError::CannotOpen { msg, .. }
        | EngineError::ChangedOnDisk { msg, .. }
        | EngineError::MacrosNotAllowed { msg, .. }
        | EngineError::StencilUnavailable { msg, .. }
        | EngineError::NotLoaded { msg, .. } => shown(msg, MOST_WORDS),
        EngineError::Disabled { reason, .. } => shown(reason, MOST_WORDS),
        EngineError::UnknownCommand(_) | EngineError::Internal { .. } => shown(&error.to_string(), MOST_WORDS),
    }
}

/// A drawing type: `file.open`, then `file.save_as`, in a session of this process; the line is the save's, and with it what is said to a person afterwards: for a draw.io file, the sentences of
/// what it could not keep.
pub(crate) fn drawing(
    file: &str,
    out: &str,
    extension: &'static str,
    (drop_macros, drop_objects, compressed): (bool, bool, bool),
) -> Result<(Value, Vec<String>), Failure> {
    export::refuse_the_drawing_itself(file, out)?;
    let mut session = crate::new_session();
    // A template is the file itself, as `roundtrip` opens one: the file is what is converted, and not a new drawing made from it.
    let opened = session
        .execute("file.open", &json!({ "path": file, "edit_template": true }))
        .map_err(|e| Failure::Message(format!("cannot open the drawing: {}", engine_words(&e))))?;
    let saved = session
        .execute("file.save_as", &json!({ "path": out, "drop_macros": drop_macros, "drop_objects": drop_objects, "compressed": compressed }))
        .map_err(|e| Failure::Message(format!("cannot save the drawing as .{extension}: {}", engine_words(&e))))?;
    // The save's own fields, picked: a warning is told by its class and in words (`warning_class`: the engine's own sentence where it holds words and numbers only, a sentence of the class where it
    // may name a part), and `other` is only a warning no class knows.
    let warnings: Vec<Value> = saved["warnings"]
        .as_array()
        .map(|w| {
            w.iter()
                .filter_map(Value::as_str)
                .map(|text| {
                    let told = warning_class::told(text);
                    json!({ "class": told.class, "words": told.words })
                })
                .collect()
        })
        .unwrap_or_default();
    let said = saved.get("written").and_then(Written::from_json).map(|what| written::words(&what)).unwrap_or_default();
    let mut line = json!({
        "in": opened["file"]["variant"],
        "out": out,
        "format": extension,
        "bytes": saved["bytes"],
        "variant": saved["variant"],
        "macros_dropped": saved["macros_dropped"],
        "parts": saved.get("parts").cloned().unwrap_or(Value::Null),
        "copied": saved.get("copied").cloned().unwrap_or(Value::Null),
        // What the file carries: the engine's own field, never a warning.
        "carried": saved.get("carried").cloned().unwrap_or(Value::Null),
        // What the check after the save found: the file read back and compared with the drawing, class by class; `null` for a save that is not checked.
        "checked": saved.get("checked").cloned().unwrap_or(Value::Null),
        "warning_count": saved["warning_count"],
        "warnings": warnings,
    });
    if opened["file"]["variant"] == "excalidraw"
        && let Some(imported) = opened.get("imported")
    {
        line["imported"] = imported.clone();
    }
    Ok((line, said))
}
