//! Data another program put on the system clipboard, read and checked.
//!
//! A window hands [`read`] the bytes of one format, with its [`Kind`]; [`read`] gives what a paste inserts ([`External`]), or says that this format holds
//! nothing to paste, or refuses it in words. It runs on the clipboard's own thread, never on a window's: pictures are decoded and re-encoded there and files
//! are read there. The insertion is `edit.paste_external` (`draw/external.rs`): one undo step, nothing of it on a refusal.
//!
//! Our rule. *What each kind becomes.* SVG: editable shapes ([`svg`]). Diagram XML as text or in HTML: editable shapes ([`drawio`]). EMF, WMF, PNG, JPEG and BMP: a picture of the bytes as they are. A
//! device-independent bitmap and a TIFF: a picture of a PNG made from their pixels, so that it is drawn (a TIFF this cannot decode is kept as it is and shown
//! as a placeholder). HTML: the first picture inside it (a `data:` address in base64), else its text as it reads ([`html`]). RTF and plain
//! text: a text box of their text. Files: the pictures among them, each as Insert, Pictures takes it; a drawing among them is named and offered, never opened by
//! a paste ([`files`]).
//!
//! Our rule. *Refusal.* A format that is broken, too large or past a budget is **refused**, and the paste ends there: a lower format is not
//! taken in its place, so that what is pasted is never silently less than what was copied. A format that holds nothing to paste (empty text, HTML with only a
//! link to a picture elsewhere) lets the next one be tried. **A format that cannot be pasted in the form a paste makes of it** (an SVG with content that has
//! no editable form, alone or inside HTML) is **passed over** ([`Read::Skipped`]): the next one is tried, and its words are said only when nothing is pasted
//! Nothing is fetched and nothing pasted is run.
//!
//! *Budgets* are per kind ([`Kind::cap`]); text is at most [`MAX_TEXT_CHARS`] characters, unless it is a diagram's XML ([`MAX_DRAWIO_BYTES`]); a picture at most [`MAX_PICTURE_BYTES`] and
//! [`MAX_PICTURE_PIXELS`]; at most [`MAX_FILES`] files and [`MAX_FILE_BYTES`] between the pictures read.

use std::sync::Arc;

use crate::draw::MAX_TEXT_CHARS;
use crate::draw::pictures::{Info, MAX_PICTURE_BYTES};

mod bitmap;
mod drawio;
mod files;
mod html;
mod rtf;
mod svg;
mod text;

pub use drawio::{MAX_DRAWIO_BYTES, WORK_PER_BYTE};
pub use files::{FileSet, MAX_FILE_BYTES, MAX_FILES, MAX_LIST_BYTES, PastedFile, list_paths};
pub use svg::{PAGE_PICTURE_ATTRIBUTE, is_page_picture, mark_page_picture};

/// The most bytes of an HTML or RTF document a paste reads.
pub const MAX_MARKUP_BYTES: usize = 16 * 1024 * 1024;
/// The most bytes of plain text: four for each of the most characters, a CR before each line, a byte order mark and a NUL.
pub const MAX_TEXT_BYTES: usize = MAX_TEXT_CHARS * 8 + 8;
/// The most bytes of an SVG a paste reads.
pub const MAX_SVG_BYTES: usize = 16 * 1024 * 1024;

/// The kinds of data a paste takes from another program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Svg,
    Emf,
    Wmf,
    Png,
    /// A packed device-independent bitmap: a header, its masks and colour table, and the pixels (`CF_DIB`, `CF_DIBV5`).
    Dib,
    /// A BMP file.
    Bmp,
    Tiff,
    Jpeg,
    /// Windows' `HTML Format`: UTF-8 behind a header of byte offsets.
    CfHtml,
    /// An HTML document or fragment, in UTF-8 or, with a byte order mark, UTF-16.
    Html,
    Rtf,
    Text,
    /// Windows' `CF_HDROP`: a `DROPFILES` header and a list of paths.
    DropFiles,
    /// A list of URIs (`text/uri-list`, a macOS file URL, or a file manager's list).
    UriList,
}

impl Kind {
    /// The most bytes of this kind that are read.
    pub fn cap(self) -> usize {
        match self {
            Kind::Svg => MAX_SVG_BYTES,
            Kind::Emf | Kind::Wmf | Kind::Png | Kind::Dib | Kind::Bmp | Kind::Tiff | Kind::Jpeg => MAX_PICTURE_BYTES as usize,
            Kind::CfHtml | Kind::Html | Kind::Rtf => MAX_MARKUP_BYTES,
            // Diagram XML comes as text; other text is held to its own cap once it is known to be no diagram.
            Kind::Text => MAX_TEXT_BYTES.max(MAX_DRAWIO_BYTES),
            Kind::DropFiles | Kind::UriList => MAX_LIST_BYTES,
        }
    }

    /// What it is called in a message.
    pub fn word(self) -> &'static str {
        match self {
            Kind::Svg => "SVG drawing",
            Kind::Emf => "EMF picture",
            Kind::Wmf => "WMF picture",
            Kind::Png => "PNG picture",
            Kind::Dib => "bitmap",
            Kind::Bmp => "BMP picture",
            Kind::Tiff => "TIFF picture",
            Kind::Jpeg => "JPEG picture",
            Kind::CfHtml | Kind::Html => "HTML",
            Kind::Rtf => "rich text",
            Kind::Text => "text",
            Kind::DropFiles | Kind::UriList => "list of files",
        }
    }
}

/// A picture to insert: its bytes as the drawing is to hold them, and what their header says.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub bytes: Arc<[u8]>,
    pub info: Info,
}

/// What a paste inserts.
#[derive(Clone, Debug, PartialEq)]
pub enum Content {
    Picture(Picture),
    /// Text with LF line ends, not empty, within [`MAX_TEXT_CHARS`].
    Text(Arc<str>),
    /// Shapes read from an SVG, in the shapes format of the clipboard, pasted as a copy of another drawing's.
    Shapes(Arc<[u8]>),
    Files(FileSet),
}

/// What was read of another program's data, for `edit.paste_external`.
#[derive(Clone, Debug, PartialEq)]
pub struct External {
    pub content: Content,
    /// What was left out or changed, in words.
    pub notes: Vec<String>,
}

// A size is never NaN: it is worked out from whole numbers.
impl Eq for External {}

/// What a read of one format gave.
#[derive(Clone, Debug, PartialEq)]
pub enum Read {
    Content(Box<External>),
    /// Nothing to paste in it, and why when there is something to say.
    Nothing(Option<String>),
    /// It cannot be pasted in the form a paste makes of this kind (an SVG with content that has no editable form): the next format is tried, and these words,
    /// which hold none of the data, are said when none is pasted.
    Skipped(String),
}

/// Reads `bytes`, one format of `kind`, within its budgets. An `Err` is a refusal, in words that hold none of the data.
pub fn read(kind: Kind, bytes: &[u8]) -> Result<Read, String> {
    if bytes.len() > kind.cap() {
        return Err(format!("the {} is larger than the {} MiB a paste takes", kind.word(), kind.cap() / (1024 * 1024)));
    }
    if bytes.is_empty() {
        return Ok(Read::Nothing(None));
    }
    match kind {
        Kind::Svg => svg::read(bytes),
        Kind::Emf | Kind::Wmf | Kind::Png | Kind::Bmp | Kind::Jpeg => bitmap::as_is(kind, bytes),
        Kind::Dib => bitmap::dib(bytes),
        Kind::Tiff => bitmap::tiff(bytes),
        Kind::CfHtml => html::cf_html(bytes),
        Kind::Html => html::document(bytes),
        Kind::Rtf => rtf::read(bytes),
        Kind::Text => text::read(bytes),
        Kind::DropFiles => files::drop_files(bytes),
        Kind::UriList => files::uri_list(bytes),
    }
}

/// A read that gave content, with no note.
fn content(content: Content) -> Read {
    Read::Content(Box::new(External { content, notes: Vec::new() }))
}
