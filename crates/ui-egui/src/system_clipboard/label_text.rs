//! The item a copy of selected label text puts on the system clipboard (the owner's Q45 (a)): the engine's offers
//! ([`TextOffers`]) in the formats the window's system has, the rich one first and the plain text beside it.
//!
//! * A desktop gets Rich Text Format, under `Rich Text Format` on Windows, `public.rtf` on macOS and `text/rtf` on X11 and Wayland. No HTML goes with it: the
//!   ruling names rich and plain text. **On Windows the Rich Text Format ends with a NUL**, as the string formats there do: the platform's own writer ends it
//!   so, its readers stop at the first NUL, and a block of clipboard memory may be longer than what was put in it.
//! * A browser has no type for Rich Text Format: it gets the HTML of the same runs.

use diacraft_clipboard::{CustomFormat, Format, Item};
use diacraft_engine::formatting::TextOffers;

use super::Platform;

/// The item of a copy of `offers` for a window of `platform`, in a browser's page when `browser`, and what could not go in it, in words. Offers with no text
/// make an item with nothing in it.
pub fn text_item(offers: &TextOffers, platform: Platform, browser: bool) -> (Item, Vec<String>) {
    let mut item = Item::new();
    let mut notes = Vec::new();
    if offers.text.is_empty() {
        return (item, notes);
    }
    let (names, rich) = if browser {
        (("HTML Format", "public.html", "text/html"), offers.html.as_ref().map(|html| html.as_bytes().to_vec()))
    } else {
        let rtf = offers.rtf.as_ref().map(|rtf| {
            let mut bytes = rtf.as_bytes().to_vec();
            if platform == Platform::Windows {
                bytes.push(0);
            }
            bytes
        });
        (("Rich Text Format", "public.rtf", "text/rtf"), rtf)
    };
    if let Some(bytes) = rich {
        let (windows, mac, mime) = names;
        let added = CustomFormat::new(windows, mac, mime)
            .map_err(|why| why.to_string())
            .and_then(|format| item.add(Format::Custom(format), bytes).map_err(|why| why.to_string()));
        if let Err(why) = added {
            notes.push(format!("Only plain text is copied: {why}"));
        }
    }
    if let Err(why) = item.add(Format::Text, offers.text.as_bytes().to_vec()) {
        notes.push(format!("The text was not copied: {why}"));
    }
    (item, notes)
}
