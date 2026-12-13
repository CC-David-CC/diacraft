//! The generator's integration tests: they run the built `diacraft-stencil-gen` and look at the files it writes. One test binary, each file a module (AGENTS.md: one test binary per crate).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![forbid(unsafe_code)]

#[cfg(all(target_os = "linux", target_env = "gnu"))]
mod other_maths;
