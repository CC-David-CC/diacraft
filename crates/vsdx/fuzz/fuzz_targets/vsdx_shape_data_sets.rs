//! `cargo fuzz run vsdx_shape_data_sets`: the reader of the shape data sets part, the solution part `CustomPropertySets` of a drawing.
//!
//! The input changes that one part of a valid package (`diacraft_vsdx_fuzz::inputs::shape_data_sets_input`), so that every input reaches the part's reader. A read gives a document or a refusal in
//! words and **never panics, aborts or runs past the fuzzer's timeout**; a part the model cannot hold is kept as bytes and said. For a document that read, a save with no change keeps the
//! part's bytes, and a drawing written from the model alone reads back with the same sets.
#![no_main]

use diacraft_vsdx::{Limits, read_partial};
use diacraft_vsdx_fuzz::{checks, inputs, package::DIR, seeds::SHAPE_DATA_SETS_PART};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some(bytes) = inputs::shape_data_sets_input(data) else { return };
    let limits = Limits::default();
    let (result, report) = read_partial(&bytes, &limits);
    checks::warnings_in_words(&report);
    assert!(report.stats.memory_peak <= limits.max_memory, "the pool was passed: {:?}", report.stats);
    match result {
        Ok(doc) => checks::shape_data_sets_survive(&bytes, &format!("{DIR}/{SHAPE_DATA_SETS_PART}"), &doc),
        Err(e) => checks::refusal_in_words(&e),
    }
});
