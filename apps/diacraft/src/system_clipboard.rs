//! The window's system clipboard on the desktop (CLIP.LIB): `diacraft-clipboard`'s service as the window's host.
//!
//! The window hands over an item on its own thread, so it waits a short time at most ([`PUT_WAIT`]): when the system does not answer in time the write goes on,
//! and the window hears how it ended ([`Put::Running`]). A system with no clipboard client (a compositor without data-control, GNOME's) refuses at once, and the
//! window gives the labels to egui's clipboard instead. A read is never waited for: it runs on the service's thread after every write made before it
//! (`diacraft_ui_egui::system_clipboard::read_offer`). Paste Special's list of the formats held and its read of one format run there the same way
//! (`list_formats`, `read_format`). Text fields keep egui's own clipboard (eframe's `clipboard` feature), but for
//! Copy and Cut of selected characters in a shape's text box, whose rich form comes here as an item.

use std::time::{Duration, Instant};

use diacraft_clipboard::{ClipboardError, Item, Pending, Service, WRITE_BUDGET, Written};
use diacraft_ui_egui::system_clipboard::{
    Listed, OneRead, PasteFormat, PendingAnswer, PendingOffer, PendingPut, Put, ShapesOffer, Snapshot, Wake, list_formats, read_format, read_offer,
};

/// The longest the window waits for the system clipboard to take an item before it lets the write go on.
pub const PUT_WAIT: Duration = Duration::from_millis(100);

/// How long a read of the system clipboard may take on the service's thread.
pub const READ_BUDGET: Duration = Duration::from_secs(3);

/// How often the window looks whether a write it waits [`PUT_WAIT`] for has ended.
const LOOK_EVERY: Duration = Duration::from_millis(2);

/// The desktop's clipboard, over a service of `diacraft-clipboard`.
pub struct Desktop {
    service: Service,
}

impl Desktop {
    /// The adapter over `service`.
    pub fn new(service: Service) -> Desktop {
        Desktop { service }
    }

    /// The adapter over this machine's clipboard, or why there is no thread for one. The system's client is opened at the first copy.
    pub fn system() -> Result<Desktop, ClipboardError> {
        Service::system().map(Desktop::new)
    }
}

/// An answer as the window takes it, with what was left out logged.
fn said(answer: Result<Written, ClipboardError>) -> Result<Written, String> {
    answer.map_err(|why| why.to_string())
}

struct Writing(Pending<Written>);

impl PendingPut for Writing {
    fn poll(&mut self) -> Option<Result<Written, String>> {
        self.0.poll().map(said)
    }

    fn cancel(&mut self) {
        self.0.cancel();
    }
}

struct Reading(Pending<ShapesOffer>);

impl PendingOffer for Reading {
    fn poll(&mut self) -> Option<ShapesOffer> {
        self.0.poll().map(|answer| answer.unwrap_or_else(offer_of))
    }
}

/// A read that could not be made, as an offer.
fn offer_of(why: ClipboardError) -> ShapesOffer {
    match why {
        ClipboardError::Closed | ClipboardError::Unavailable(_) => ShapesOffer::Unavailable,
        other => ShapesOffer::Unreadable(other.to_string()),
    }
}

/// Paste Special's answer from the service's thread.
struct Answering<T>(Pending<T>, fn(ClipboardError) -> T);

impl<T> PendingAnswer<T> for Answering<T> {
    fn poll(&mut self) -> Option<T> {
        self.0.poll().map(|answer| answer.unwrap_or_else(self.1))
    }
}

/// An answer known at once.
struct Known<T>(Option<T>);

impl<T> PendingAnswer<T> for Known<T> {
    fn poll(&mut self) -> Option<T> {
        self.0.take()
    }
}

/// A list that could not be made, in words.
fn unlisted(why: ClipboardError) -> Result<Listed, String> {
    Err(why.to_string())
}

/// A read of one format that could not be made, as a read.
fn unread(why: ClipboardError) -> OneRead {
    OneRead::Read(offer_of(why))
}

/// An offer known at once.
struct Ready(Option<ShapesOffer>);

impl PendingOffer for Ready {
    fn poll(&mut self) -> Option<ShapesOffer> {
        self.0.take()
    }
}

impl diacraft_ui_egui::SystemClipboard for Desktop {
    fn put(&mut self, item: Item, wake: Wake) -> Put {
        let mut pending = match self.service.start(WRITE_BUDGET, wake, move |client, deadline| client.write(item, deadline)) {
            Ok(pending) => pending,
            Err(why) => return Put::Failed(why.to_string()),
        };
        let until = Instant::now() + PUT_WAIT;
        loop {
            match pending.poll().map(said) {
                Some(Ok(written)) => return Put::Done(written),
                Some(Err(why)) => return Put::Failed(why),
                None if Instant::now() >= until => return Put::Running(Box::new(Writing(pending))),
                None => std::thread::sleep(LOOK_EVERY),
            }
        }
    }

    fn read_shapes(&mut self, trust_own: bool, wake: Wake) -> Option<Box<dyn PendingOffer>> {
        let started = self.service.start(READ_BUDGET, wake, move |client, deadline| Ok(read_offer(client, trust_own, deadline)));
        Some(match started {
            Ok(pending) => Box::new(Reading(pending)),
            Err(why) => Box::new(Ready(Some(offer_of(why)))),
        })
    }

    fn lists_formats(&self) -> bool {
        true
    }

    fn list_formats(&mut self, wake: Wake) -> Option<Box<dyn PendingAnswer<Result<Listed, String>>>> {
        let started = self.service.start(READ_BUDGET, wake, move |client, deadline| Ok(list_formats(client, deadline)));
        Some(match started {
            Ok(pending) => Box::new(Answering(pending, unlisted)),
            Err(why) => Box::new(Known(Some(unlisted(why)))),
        })
    }

    fn read_format(&mut self, format: PasteFormat, snapshot: Option<Snapshot>, wake: Wake) -> Option<Box<dyn PendingAnswer<OneRead>>> {
        let started = self.service.start(READ_BUDGET, wake, move |client, deadline| Ok(read_format(client, format, snapshot.as_ref(), deadline)));
        Some(match started {
            Ok(pending) => Box::new(Answering(pending, unread)),
            Err(why) => Box::new(Known(Some(unread(why)))),
        })
    }
}
