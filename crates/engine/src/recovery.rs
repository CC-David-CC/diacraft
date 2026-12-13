//! Native crash recovery: snapshot encoding and a detached recovered drawing.

use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::Path;
use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_native::{Kind, Ledger, Limits, State, WriteOptions};

/// Most bytes one recovery package may hold.
pub const MAX_BYTES: u64 = 64 * 1024 * 1024;
const WRITER: &str = "DiaCraft recovery";

/// The immutable data a background snapshot writer needs, not a second editing session.
pub struct Capture {
    pub(crate) doc: Arc<Document>,
    pub(crate) baseline: Option<Arc<Document>>,
    pub(crate) ids: BTreeMap<u32, u32>,
    pub(crate) _memory: crate::memory::Hold,
}

impl Capture {
    /// Writes only to the recovery store's temporary path. The current file is not accessed.
    pub fn write(&self, path: &Path) -> Result<(), String> {
        let held = crate::memory::held();
        let mut limits = Limits::for_save(held).map_err(|why| why.to_string())?;
        limits.max_file_bytes = limits.max_file_bytes.min(MAX_BYTES);
        let mut ids = self.ids.clone();
        if let Some(baseline) = &self.baseline {
            for page in baseline.pages.iter() {
                let mut stack: Vec<_> = page.shapes.iter().collect();
                let mut highest = 0;
                while let Some(shape) = stack.pop() {
                    highest = highest.max(shape.id);
                    stack.extend(shape.children.iter());
                }
                ids.entry(page.id).and_modify(|stored| *stored = (*stored).max(highest)).or_insert(highest);
            }
        }
        let state = State { ledger: Ledger(ids), content_stamp: None };
        let options = WriteOptions { kind: Kind::Drawing, written_by: WRITER.to_owned(), preview: None, limits };
        let made = diacraft_native::write(&self.doc, &state, None, &options).map_err(|why| why.to_string())?;
        let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(path).map_err(|why| why.to_string())?;
        file.write_all(&made.bytes).and_then(|()| file.sync_all()).map_err(|why| why.to_string())
    }
}

/// A pending recovered model retains a memory charge until the UI installs or discards it.
pub struct Recovered {
    pub(crate) read: crate::nativefile::Read,
    pub(crate) _memory: crate::memory::Hold,
}

/// Read under the package and process budgets, without binding the result to a file.
pub fn read(path: &Path) -> Result<Recovered, String> {
    let reservation = crate::memory::reserve_read();
    let bytes = crate::file::read_file(path, MAX_BYTES.min(reservation.bytes())).map_err(|why| why.to_string())?;
    let limits = crate::nativefile::open::limits_of(&reservation);
    let mut read = crate::nativefile::read_native(&bytes, &limits).map_err(|why| why.to_string())?;
    let memory = crate::memory::Hold::new(read.model_bytes);
    crate::draw_stand_ins(&mut read.doc);
    Ok(Recovered { read, _memory: memory })
}

#[cfg(test)]
mod tests;
