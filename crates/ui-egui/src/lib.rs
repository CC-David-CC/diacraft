//! The DiaCraft egui interface: the window and the control channel's side of it.
//!
//! [`DiacraftApp`] is an `eframe::App`. It owns a [`diacraft_engine::Session`] and reads from it; the
//! window changes the document only by running commands (`DiacraftApp::execute`). Colours come from
//! [`theme::Tokens`] and nowhere else.
//!
//! The window is the layout: a title bar (`title_bar`), a tab row and ribbon
//! ([`ribbon`]), the Shapes window (`shapes_window`), the drawing area ([`canvas`]) with its page tabs
//! (`page_tabs`), a status bar (`status_bar`), and the File view (`backstage`) over them. Icons are drawn
//! in code ([`icons`]). What the window itself remembers is in [`state`], and the commands that change it in
//! [`commands`].
//!
//! At its start the window shows a splash popup (the octopus cover, the version, the git release, the year and the licence), and `app.about` shows it again ([`splash`]).
//!
//! The control channel is how tests, agents and the CLI drive the running window. The transport (a
//! loopback TCP server) belongs to the desktop app; this crate takes a [`ControlInbox`], a channel of
//! [`ControlRequest`]s, and answers each on the frame thread. See [`control`] for the methods and
//! `docs/control-protocol.md` for the wire protocol.
//!
//! Nothing here depends on a windowing backend, so the crate builds for the web as well; only the
//! control channel and screenshots are never used there.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

mod app;
mod arrange;
mod ask;
mod asset_host;
mod backstage;
pub mod branding;
mod callout_fields_ui;
pub mod canvas;
pub mod clipboard;
pub mod clock;
mod colors_dialog;
pub mod commands;
mod comments_ui;
mod compare_ui;
mod configure_refresh;
mod container_ui;
pub mod control;
mod data_file;
mod data_graphic_edit_ui;
mod data_graphic_item_ui;
mod data_graphic_ranges;
mod data_graphic_rename;
mod data_graphic_ui;
mod data_selector;
mod data_set_dialogs;
mod date_picker;
mod doc_properties;
#[cfg(not(target_arch = "wasm32"))]
mod document_opens;
mod drop_dialogs;
mod drop_files;
pub mod edit;
mod export;
mod external_data;
mod file_dialog;
mod file_host;
mod file_open;
mod find_dialog;
mod findings;
mod follow_notice;
pub mod font_list;
pub mod fonts;
pub mod format;
mod format_fx;
mod garden_dialogs;
mod help;
pub mod icon_image;
pub mod icons;
mod insert_callout;
mod insert_field;
mod insert_link_target;
mod insert_links;
mod insert_picture;
mod insert_screen_tip;
mod insert_symbol;
#[cfg(kani)]
mod kani_proofs;
mod language_list;
mod launch;
pub mod layers_dialog;
pub mod licenses;
mod link_data_wizard;
mod link_open;
mod localization;
mod measure;
pub mod new_page;
pub mod notice;
mod open_note;
mod open_page;
pub mod operations;
mod operations_dialog;
mod options_dialog;
mod org_family_ui;
mod org_import;
mod org_style_ui;
mod org_ui;
mod page_chooser;
mod page_design_ui;
mod page_host;
mod page_setup;
mod page_tabs;
mod painter;
mod panes;
mod paste_hyperlink;
mod paste_special;
pub mod prefs_host;
mod presentation;
pub mod print;
mod print_preview;
mod print_view;
mod protection_dialog;
mod quick_import;
mod recent;
pub mod recent_menu;
#[cfg(not(target_arch = "wasm32"))]
mod recovery;
mod refresh_conflicts;
mod refresh_data;
mod relayout_ui;
pub mod render_worker;
mod reports_dialog;
mod reports_run;
pub mod ribbon;
pub mod ruler_grid_dialog;
pub mod sample_page;
mod save;
mod save_kinds;
mod save_note;
mod schedule_dialogs;
mod select_by_type;
mod shape_data;
mod shapes_window;
mod sheet;
pub mod shortcuts;
pub mod snap_dialog;
pub mod snap_reader;
pub mod splash;
mod startup_wizard;
pub mod state;
mod status_bar;
pub mod status_menu;
pub mod stencil_files;
mod stencil_host;
mod stencil_wait;
pub mod stencils;
mod swimlane_ui;
pub mod system_bin;
pub mod system_clipboard;
pub mod template_art;
pub mod template_previews;
mod text_dialog;
pub mod theme;
mod theme_colours_dialog;
mod theme_preview;
pub mod tile_ends;
mod title_bar;
mod web_export;
mod widgets;
pub mod window_settings;
pub mod work;
mod zoom_dialog;

pub use app::{DiacraftApp, Element, Probe, Stage, WindowButton, WindowButtons};
pub use asset_host::{Asset, AssetHost, Bytes, Fetch};
pub use control::{ControlInbox, ControlReply, ControlRequest, Ticket};
pub use data_file::DataPickers;
#[cfg(not(target_arch = "wasm32"))]
pub use document_opens::DocumentOpens;
pub use drop_files::{MAX_DROP_FILES, drop_place};
pub use export::{ExportPicker, export_failure_text};
pub use file_dialog::FileDialog;
pub use file_host::{Delivered, DroppedFile, FileHost, Want, place, safe_name};
pub use file_open::{FilePicker, refusal_text};
pub use help::{DIALOGS, Dialog, Need, places_there as help_places_there, places_to_cover as help_places_to_cover};
pub use launch::start_session;
pub use link_open::{ActivationTokens, OpenError, UrlOpener};
pub use page_host::{ALT_KEYS_SAFE, Browser, Offer, PageHost, WindowKind, alt_keys_safe_in, browser_of, offer_for};
pub use page_setup::{DialogTab, PageSetupState};
pub use panes::{Branch, Pane, PanesState, Space};
pub use print::{Destination, Duplex, PageRange, PrintCancel, PrintChoices, PrintJob, PrintService, PrinterInfo};
pub use save_kinds::{SaveKind, SavePicker, SaveRequest};
pub use state::{CanvasReport, PictureReport};
pub use stencil_host::{MOST_AT_ONCE, StencilFetch, StencilHost};
pub use system_bin::SystemBin;
pub use system_clipboard::SystemClipboard;
pub use web_export::{FileOpener, PagesToPublish, WebPageOptions};
