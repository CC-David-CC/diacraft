//! The SVG crate's integration tests: one binary, each file a module (AGENTS.md: one test binary per crate).
//!
//! Documents are built in code with the testkit, exported, and read back with the strict XML parser of `opc`, which knows nothing of the
//! writer. Every assertion is a value: a pixel position, a colour, a number of stops, the characters of a text.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![forbid(unsafe_code)]

mod alt_text;
mod arrow_shadows;
mod custom_patterns;
mod effects;
mod gradient_pattern;
mod hostile;
mod html;
mod line_end_fill;
mod read;
mod read_cr_clips;
mod read_cr_text;
mod read_cr_use;
mod read_edges;
mod read_export;
mod read_features;
mod read_fuzz;
mod read_hostile;
mod read_stretched;
mod read_support;
mod support;
mod svg;
