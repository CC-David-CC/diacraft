//! Putting on a page what a paste read from another program (`crate::external`). One edit: a refusal leaves the document as it was.
//!
//! Our rule. *Place.* At the place asked, the middle of what is pasted goes there; with none, to the middle of the page, and a further paste of the
//! same content a step right and down of where the paste before put it (the step: 3% of the page's width). A picture is as big as Insert, Pictures
//! makes it. Text is a text box as wide as its longest line at a rough width, at most eight inches or four fifths of the page, and tall enough for its lines. The shapes of an SVG keep their size
//! on paper on a page of any drawing scale. Several pictures of a list of files step by it each. Every shape is new, on the active layers, in front, takes the page's theme as a drawn text box does, and an Auto Size page grows.

use diacraft_doc::Document;

use super::links::LinkSpec;
use super::pictures::{self, Where};
use super::{Clipboard, PasteRoute, Pasted, Placement, Problem};
use crate::external::{Content, External, Picture};

/// The width of a letter, a line's height and the margins of a text box, in inches, as a rough measure of pasted text.
const LETTER: f64 = 0.09;
const LINE: f64 = 0.2;
const MARGIN: f64 = 0.1;
const MOST_WIDTH: f64 = 8.0;

/// The size in paper inches of a text box for `text` on a page `page_width` by `page_height`.
fn box_of(text: &str, page_width: f64, page_height: f64) -> (f64, f64) {
    let longest = text.lines().map(|line| line.chars().count()).max().unwrap_or(0);
    let widest = (0.8 * page_width).clamp(1.0, MOST_WIDTH);
    let width = (longest as f64 * LETTER + MARGIN).clamp(1.0, widest);
    let letters = ((width - MARGIN) / LETTER).max(1.0).floor() as usize;
    let lines: usize = text.split('\n').map(|line| line.chars().count().div_ceil(letters).max(1)).sum();
    let height = (lines as f64 * LINE + MARGIN).clamp(crate::stencil::TEXT_BOX_HEIGHT, (0.8 * page_height).max(crate::stencil::TEXT_BOX_HEIGHT));
    (width, height)
}

/// Where a paste of another program's content goes, in paper inches: at `at`, else a step right and down of `last`, where the paste before put the same content, else the middle of the page.
pub(crate) fn external_centre(doc: &Document, page: u32, at: Option<(f64, f64)>, last: Option<(f64, f64)>) -> Result<(f64, f64), Problem> {
    super::require_page(doc, page)?;
    match (at, last) {
        (Some((x, y)), _) => Ok((super::checked("x", x)?, super::checked("y", y)?)),
        (None, Some((x, y))) => {
            let step = paper_step(doc, page);
            Ok((super::checked("x", x + step)?, super::checked("y", y - step)?))
        }
        (None, None) => middle(doc, page, 0),
    }
}

/// Where the next pasted link goes with no place asked: the middle of the page, `steps` steps on.
fn middle(doc: &Document, page: u32, steps: u32) -> Result<(f64, f64), Problem> {
    let setup = super::read_setup(doc, page)?;
    let offset = f64::from(steps) * paper_step(doc, page);
    Ok((setup.width / 2.0 + offset, setup.height / 2.0 - offset))
}

/// The page's paste step ([`super::paste_step`]) in paper inches.
fn paper_step(doc: &Document, page: u32) -> f64 {
    super::paste_step(doc, page) / super::units_per_inch(doc, page)
}

/// One shape more: the highest id given so far and the pasted list.
struct Made {
    ids: Vec<u32>,
    highest: u32,
}

/// Inserts `external` on `page` centred at `centre` (paper inches, [`external_centre`]). New ids are above `above`. A text box made of it follows the page's theme with `follow`
/// (Apply Theme to New Shapes).
pub(crate) fn insert(doc: &mut Document, page: u32, external: &External, centre: (f64, f64), above: u32, follow: bool) -> Result<Pasted, Problem> {
    super::require_page(doc, page)?;
    let mut made = Made { ids: Vec::new(), highest: above };
    match &external.content {
        Content::Picture(picture) => insert_picture(doc, page, picture, centre, &mut made)?,
        Content::Files(files) => {
            let step = paper_step(doc, page);
            for (at, file) in files.pictures.iter().enumerate() {
                let offset = at as f64 * step;
                insert_picture(doc, page, &file.picture, (centre.0 + offset, centre.1 - offset), &mut made)?;
            }
        }
        Content::Text(text) => insert_text(doc, page, text, centre, &mut made, follow)?,
        Content::Shapes(fragment) => return insert_shapes(doc, page, fragment, centre, &made, &external.notes),
    }
    let created = made.ids.len();
    Ok(Pasted { ids: made.ids, created, highest: made.highest, notes: external.notes.clone() })
}

/// The shapes of an SVG, whose drawing units are inches, pasted as a copy of another drawing's with the middle of their box at `centre` (paper inches), and
/// resized as one to the page's drawing scale, so that they keep their size on paper.
fn insert_shapes(doc: &mut Document, page: u32, fragment: &[u8], centre: (f64, f64), made: &Made, notes: &[String]) -> Result<Pasted, Problem> {
    let reservation = crate::memory::reserve_read_brief();
    let limits =
        diacraft_native::Limits { max_memory: reservation.bytes().min(crate::nativefile::open::READ_BUDGET), ..diacraft_native::fragment::limits() };
    let copy = Clipboard::from_fragment(fragment, &limits)?;
    let k = super::read_setup(doc, page)?.units_per_inch;
    let (x, y) = (super::checked("x", centre.0 * k)?, super::checked("y", centre.1 * k)?);
    let mut pasted = super::paste_shapes(doc, page, &copy, Placement::CenterAt(x, y), made.highest, PasteRoute::Paste)?;
    if (k - 1.0).abs() > f64::EPSILON {
        let (left, bottom, right, top) = copy.bounds();
        let (width, height) = ((right - left) * k, (top - bottom) * k);
        super::resize_shapes(doc, page, &pasted.ids, (x - width / 2.0, y - height / 2.0, width, height))?;
    }
    super::fit_page(doc, page, &pasted.ids)?;
    pasted.notes.splice(0..0, notes.iter().cloned());
    Ok(pasted)
}

fn insert_picture(doc: &mut Document, page: u32, picture: &Picture, centre: (f64, f64), made: &mut Made) -> Result<(), Problem> {
    let place = Where { centre: Some(centre), ..Where::default() };
    let inserted = pictures::insert_picture(doc, page, &picture.info, picture.bytes.clone(), &place, made.highest)?;
    made.highest = inserted.id;
    made.ids.push(inserted.id);
    Ok(())
}

/// Our rule: a new text box showing `text`, with one hyperlink to `address` whose description is `text`, centred at `at` (paper inches), or
/// at the middle of the page `steps` steps on, as pasted text is. New ids are above `above`. One edit: a refusal of the link (an address
/// `hyperlink.set` does not take) leaves the document as it was.
pub(crate) fn insert_link(
    doc: &mut Document,
    page: u32,
    (address, text): (&str, &str),
    at: Option<(f64, f64)>,
    steps: u32,
    above: u32,
    follow: bool,
) -> Result<Pasted, Problem> {
    super::require_page(doc, page)?;
    let centre = match at {
        Some((x, y)) => (super::checked("x", x)?, super::checked("y", y)?),
        None => middle(doc, page, steps)?,
    };
    let mut made = Made { ids: Vec::new(), highest: above };
    insert_text(doc, page, text, centre, &mut made, follow)?;
    let link = LinkSpec { address: Some(address.to_owned()), description: Some(text.to_owned()), ..LinkSpec::default() };
    super::links::set_links(doc, page, made.highest, &[link])?;
    let created = made.ids.len();
    Ok(Pasted { ids: made.ids, created, highest: made.highest, notes: Vec::new() })
}

fn insert_text(doc: &mut Document, page: u32, text: &str, (x, y): (f64, f64), made: &mut Made, follow: bool) -> Result<(), Problem> {
    let setup = super::read_setup(doc, page)?;
    let k = setup.units_per_inch;
    let (width, height) = box_of(text, setup.width, setup.height);
    let info = super::add_text_box_above(doc, page, (x * k, y * k), (width * k, height * k), text, made.highest, false)?;
    // As a text box the person draws (`text.box`).
    crate::theme::new_shapes(doc, page, &[info.id], follow)?;
    super::layers::join_active(doc, page, info.id)?;
    super::fit_page(doc, page, &[info.id])?;
    made.highest = info.id;
    made.ids.push(info.id);
    Ok(())
}
