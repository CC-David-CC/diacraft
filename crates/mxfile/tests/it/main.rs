//! The `mxfile` crate's integration tests: one binary, each file a module (AGENTS.md: one test binary per crate).
//!
//! Every input is built in code: by hand from the draw.io specifications (whose vectors carry their id in the name of the test that
//! holds the reader to them), or by `diacraft_testkit::mxfile`, the tests' own encoder (the forward steps: URI-encode, raw DEFLATE at level 9, Base64), or as a hostile
//! case that no honest writer makes (`hostile.rs`). No file made by any other program is read, and none is committed. A test compares the XML a page decodes to, never
//! the compressed bytes. Tests may unwrap and panic: a failing assertion is the point of a test.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![forbid(unsafe_code)]

mod counting;
mod door;
mod edge_hostile;
mod edge_vectors;
mod embed_vectors;
mod embed_write;
mod file_vectors;
mod fuzz;
mod hostile;
mod html_document;
mod label_fuzz;
mod label_hostile;
mod label_table;
mod library_cloud;
mod library_marks;
mod library_turned;
mod mapping_hostile;
mod mapping_vectors;
mod memory_counted;
mod page_fuzz;
mod picture_vectors;
mod props;
mod sniff;
mod stencil_vectors;
mod steps;
mod style_hostile;
mod style_props;
mod style_vectors;
mod text_direction;
mod text_hostile;
mod text_vectors;
mod write_file;
mod write_html;
mod write_stencil;

/// The allocator of this binary: the system's, with a count of what is asked for and given back, for `memory_counted`. Every call goes on to the system's unchanged.
#[global_allocator]
static GLOBAL: &stats_alloc::StatsAlloc<std::alloc::System> = &stats_alloc::INSTRUMENTED_SYSTEM;

/// The name of the first page of a drawing.
pub(crate) fn name0(doc: &diacraft_doc::Document) -> String {
    doc.pages.get(0).map(|p| p.name.to_string()).unwrap_or_default()
}

/// The reader's own limits, for the whole run: a [`diacraft_mxfile::Reading`] borrows the limits it is held to.
pub(crate) fn limits() -> &'static diacraft_mxfile::Limits {
    static LIMITS: std::sync::OnceLock<diacraft_mxfile::Limits> = std::sync::OnceLock::new();
    LIMITS.get_or_init(diacraft_mxfile::Limits::default)
}
