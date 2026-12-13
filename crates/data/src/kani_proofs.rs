//! Kani proof harnesses for the data crate. The CSV writer's guard against a cell read as a formula and its reading of a plain number (`csv_write::would_run`,
//! `is_plain_number`) are private to `csv_write.rs`, and their harnesses are beside them there. Run with `cargo xtask kani`
//! (`docs/development.md`, Proofs).
//!
//! Adds the reading of a table's number formats (`dates::closing`, `code_is_date`) and of a Windows-1252 text file
//! (`encoding::windows_1252`), whose harnesses are beside them in `dates.rs` and `encoding.rs`.
