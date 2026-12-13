//! The DiaCraft engine façade.
//!
//! Every user-visible action is a command with a stable id and JSON params. The window, the control
//! channel, the CLI and the MCP server all go through [`Session::execute`], so they cannot disagree.
//! A [`Session`] holds the open document, its undo [`History`] and a journal of what ran; a command
//! that fails or panics leaves all of it as it was ([`guard`]).
//!
//! The document is the ShapeSheet model (`diacraft_doc`), and every edit is a cell write that can be undone. The commands make, format,
//! arrange, set up, snap, theme, combine, print, export, open and save drawings, stencils and templates ([`cmd`], [`draw`], [`snap`], [`theme`],
//! [`mod@print`], [`stencil`], [`template`]). A file is read and saved in three formats, by what its bytes say: the VSDX types ([`mod@file`]), the
//! OpenDocument drawing ([`odgfile`]) and DiaCraft's own `.diacraft` ([`nativefile`]), and the process holds every read to one budget of memory
//! ([`memory`]).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

// The draw.io reader (`diacraft-mxfile`, layer 3) is declared ahead of the module that opens those files with it. Naming it here keeps cargo from reporting it as an unused dependency until
// then (and keeps the workspace's entry for it used); the module that reads a draw.io file takes this line's place.
use diacraft_mxfile as _;

pub mod across;
pub mod build_info;
mod calc_index;
pub mod check;
pub mod cmd;
mod data_import;
mod data_refresh;
pub mod data_units;
pub mod diff;
pub mod draw;
pub mod drawiofile;
mod drop_kind;
pub mod error;
pub mod external;
pub mod svgfile;
pub use diacraft_data as data;
pub mod file;
pub mod file_access;
pub mod formatting;
pub mod guard;
pub mod history;
pub mod iconset;
pub mod import;
pub mod journal;
mod json_object;
pub mod lengths;
pub mod line_styles;
pub mod measure;
pub mod memfs;
pub mod memory;
pub mod nativefile;
pub mod odgfile;
mod open_threads;
pub mod org_import;
mod picture_standin;
pub mod print;
#[cfg(not(target_arch = "wasm32"))]
pub mod recovery;
pub mod report;
pub mod sample;
pub mod schedule;
mod session;
mod setf_note;
pub mod sheetview;
pub mod snap;
pub mod startup_wizard;
pub mod stencil;
pub mod template;
mod text;
pub mod theme;
pub mod threads;
pub mod undo_label;
pub mod validate;
pub mod view;
pub mod webpage;

#[cfg(kani)]
mod kani_proofs;

pub use cmd::{Arrived, CommandInfo, CommandSpec, Enabled, MAX_BATCH_STEPS, Run, command_specs, find_command, param_keys};
pub use diacraft_doc as doc;
/// The shapes format of the clipboard and its names on each system, for a window's host to offer it by.
pub use diacraft_native::fragment as native_fragment;
/// The person's settings: `config.toml`, the dictionaries and the AutoCorrect lists, one [`Profile`](diacraft_prefs::Profile) for the window, the command line and
/// the MCP server (the crate `diacraft-prefs`, below the engine, so that its hostile-input parts are fuzzed on their own).
pub use diacraft_prefs as prefs;
pub use draw::data_linking::{data_cell_number, data_cell_shown, graphic_after_link};
pub use drop_kind::{DropKind, drop_kind};
pub use error::{EngineError, OpenProblem, Result};
pub use history::History;
pub use journal::{JOURNAL_LIMIT, JOURNAL_MAX_BYTES, JOURNAL_SLACK, Journal};
pub use json_object::json_object;
pub use picture_standin::draw_stand_ins;
pub use session::{ClipboardOffer, CopiedShapes, HeldMemory, Received, Session};
pub use setf_note::dropped_words as setf_dropped_words;
pub use text::shown;

pub mod scenejsonfile;
