//! The engine's integration tests: one binary, each file a module (AGENTS.md: one test binary per crate).
//!
//! Tests may unwrap and panic: a failing assertion is the point of a test.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![forbid(unsafe_code)]

mod across;
mod alt_text;
mod alt_text_files;
mod alt_text_odg;
mod arrange;
mod automation_roots;
mod background_color;
mod batch;
mod bmp_alpha;
mod book_d3d15;
mod book_funcs;
mod book_inherited_fields;
mod book_template_dates;
mod bpmn_inherit;
mod business_process;
mod callout_decor;
mod callout_fields;
mod callout_files;
mod callouts;
mod cell_order;
mod cell_text;
mod change_shape;
mod change_shape_files;
mod change_shape_ids;
mod change_shape_limits;
mod change_shape_names;
mod change_shape_save;
mod check_diagram;
mod classifier_files;
mod classifier_lists;
mod classifier_odg_look;
mod clip_picture;
mod clip_shapes;
mod clipboard;
mod clipboard_limits;
mod cloud_stencils;
mod command_sweep;
mod commands;
mod comments;
mod comments_files;
mod comments_replies;
mod compare_drawings;
mod compartment_scale;
mod conn_points;
mod conn_points_costs;
mod conn_points_edges;
mod conn_points_files;
mod conn_points_glue;
mod conn_points_marker;
mod conn_points_reopen;
mod conn_refs;
mod connect_auto;
mod connect_bend_return;
mod connect_connector;
mod connect_connector_drawio;
mod connect_cost;
mod connect_files;
mod connect_hand;
mod connect_jumps;
mod connect_neighbour;
mod connect_recalc;
mod connect_reroute;
mod connect_routable;
mod connect_setting;
mod connect_slant;
mod connect_style;
mod connect_walkglue;
mod connect_whole;
mod connect_wholesave;
mod connector_default_fill;
mod connector_split;
mod container;
mod container_cycles;
mod container_files;
mod container_hostile;
mod container_more;
mod control_handles;
mod cr_containers;
mod crows_foot_lists;
mod custom_patterns;
mod data_graphic;
mod data_import;
mod data_link;
mod data_linking;
mod data_refresh;
mod decor_lines;
mod decor_lines_render;
mod del_markers;
mod delete_connectors;
mod doc_properties;
mod document_sketch;
mod double_click;
mod draw_tools;
mod drawio_curves;
mod drawio_edge_glue;
mod drawio_embed;
mod drawio_label_line;
mod drawio_library;
mod drawio_library_cloud;
mod drawio_open;
mod drawio_paste;
mod drawio_right_angle;
mod drawio_save_group_1d;
mod drawio_save_labels;
mod drawio_save_memory;
mod drawio_save_reopen;
mod drawio_save_route;
mod drawio_save_shapes;
mod drawio_save_text;
mod drawio_save_theme;
mod drawio_turned;
mod drawio_write_losses;
mod drop_page_scan;
mod drop_resave;
mod drop_scale;
mod drop_scale_root;
mod drop_sizes;
mod edit;
mod edit_cost;
mod edit_file;
mod edit_foreign;
mod edit_handle_text;
mod edit_ids;
mod edit_index;
mod edit_random;
mod edit_render;
mod edit_review;
mod edit_route;
mod edit_scope;
mod edit_text;
mod editor_paragraphs;
mod effects_commands;
mod effects_extrusion;
mod effects_extrusion_read;
mod effects_files;
mod effects_theme;
mod embellishments;
mod empty_text;
mod endfill_fixtures;
mod endfill_roundtrip;
mod engineering_electrical;
mod export;
mod external_command;
mod external_fuzzed;
mod external_paste;
mod face_query;
mod field_colour;
mod fields;
mod fields_odg;
mod figure_scale;
mod find;
mod find_cost;
mod fit_to_drawing;
mod flip_line;
mod format;
mod format_cost;
mod format_file;
mod format_group_hidden;
mod format_para;
mod format_para_cmd;
mod format_para_files;
mod format_range;
mod format_scale;
mod format_text;
mod formatfx;
mod formatfx_cost;
mod formatfx_files;
mod formats;
mod formula_case;
mod formula_glue;
mod garden;
mod garden_art;
mod garden_key;
mod garden_panel_files;
mod garden_panel_fuzzed;
mod garden_panel_hooks;
mod general_rectangle;
mod glued_fields;
mod glyph_fallback;
mod grid_look;
mod group;
mod group_frame;
mod group_geometry;
mod group_members;
mod group_size;
mod guard;
mod guide_points;
mod help;
mod history;
mod history_bytes;
mod html_export;
mod hyperlinks;
mod hyperlinks_add;
mod icon_stencils;
mod iconset;
mod infographics;
mod inherit_pass;
mod inherited_names;
mod inherited_text;
mod insert_files;
mod instance_names;
mod journal;
mod jump_zero;
mod kubernetes_icons;
mod lang_files;
mod layers;
mod layers_files;
mod layers_locked_edits;
mod layers_locked_last;
mod layers_locked_more;
mod link_frames;
mod list_fixups;
mod lockcell;
mod lockform;
mod lockrules_b;
mod master_line_cells;
mod master_looks;
mod master_looks_b;
mod master_looks_c;
mod master_looks_d;
mod master_references;
mod master_unique_ids;
mod measure_fonts;
mod measure_units;
mod memfs_files;
mod model_guard;
mod move_delete_trip;
mod move_lock;
mod name_dot_id;
mod native_common;
mod native_cost;
mod native_default;
mod native_file;
mod native_memory;
mod native_odg;
mod native_reopen;
mod native_sniff;
mod native_speed;
mod network_classic;
mod next_shape;
mod noop_edits;
mod odg_build;
mod odg_carry_names;
mod odg_connect;
mod odg_connector_glue;
mod odg_copy;
mod odg_cross_fontname;
mod odg_custom_glue_and_links;
mod odg_dash_chain;
mod odg_dashes;
mod odg_faults;
mod odg_fields_across;
mod odg_fields_back;
mod odg_file;
mod odg_findings_trip;
mod odg_flat;
mod odg_flat_saveas;
mod odg_flip;
mod odg_flip_model;
mod odg_flipglue;
mod odg_flipturn;
mod odg_formula_color;
mod odg_frameglue;
mod odg_fx;
mod odg_glue_edit;
mod odg_glue_writes;
mod odg_gradients;
mod odg_group_alt_text;
mod odg_group_data_flat;
mod odg_group_frame;
mod odg_group_geom;
mod odg_group_keys;
mod odg_group_refusal_words;
mod odg_group_reordered;
mod odg_group_save_again;
mod odg_group_sizes;
mod odg_group_text;
mod odg_groups;
mod odg_groupturn;
mod odg_hold;
mod odg_keptns;
mod odg_limits;
mod odg_masters;
mod odg_memory;
mod odg_model_measure;
mod odg_new_shape_losses;
mod odg_newsave;
mod odg_newsave_more;
mod odg_note;
mod odg_objects_kept;
mod odg_odftag;
mod odg_package;
mod odg_pagekeep;
mod odg_pages;
mod odg_poly1d;
mod odg_poly1d_arcs;
mod odg_polyline;
mod odg_pose_formula;
mod odg_random;
mod odg_readnote;
mod odg_refusal_ways;
mod odg_refused;
mod odg_regroup;
mod odg_resave;
mod odg_root_text_defaults;
mod odg_safe;
mod odg_save_note_trips;
mod odg_secname;
mod odg_section_name_handles;
mod odg_section_nodes;
mod odg_shadow;
mod odg_splice_flip;
mod odg_splice_flip2;
mod odg_stencils;
mod odg_text;
mod odg_text_defaults;
mod odg_trailing_space;
mod odg_trip_lengths;
mod odg_untouched_routes;
mod odg_untouched_twins;
mod odg_visit_empty_paragraph_style;
mod odg_visit_run_style;
mod odg_visit_shape_ids;
mod odg_visit_shapes;
mod odg_visit_shared_paragraph_style;
mod odg_visit_styles;
mod odg_visit_text;
mod odg_visit_underline;
mod odg_vsdx_objects;
mod odg_wholeglue;
mod odgout_masters;
mod open;
mod org_cards;
mod org_families;
mod org_groups;
mod org_import;
mod org_names;
mod org_style;
mod orgchart;
mod orgchart_files;
mod own_frames;
mod page_copy;
mod page_decor;
mod page_defaults;
mod page_frame_pin;
mod page_galleries;
mod page_links;
mod page_name;
mod page_names_save;
mod page_numbers;
mod page_order;
mod page_origin;
mod page_readers;
mod page_setup;
mod page_setup_cost;
mod page_unique;
mod painter_links;
mod panel;
mod panels;
mod panels_cost;
mod par_open;
mod par_save;
mod paste_hyperlink;
mod picture_frame_images_and_extruded_glue;
mod picture_svg_webp;
mod pictures;
mod place;
mod places_guard;
mod print;
mod prop_empty_prompt;
mod protect;
mod protection;
mod reached_pages;
mod read_room;
mod rebuilt_places;
mod relayout;
mod relayout_files;
mod report_export;
mod report_inventory;
mod resave_sweep;
mod resize_locks;
mod resize_set;
mod reverse_ends;
mod ribbon_down;
mod root_style_files;
mod rotate_diagram;
mod route_behavior;
mod route_clear;
mod route_fixed;
mod route_readers;
mod route_readers_cells;
mod route_readers_edits;
mod route_settings;
mod row_types;
mod ruler_grid;
mod sample;
mod save;
mod save_check;
mod save_check_before;
mod save_check_cost;
mod save_check_faces;
mod save_check_formulas;
mod save_check_json;
mod save_check_misses;
mod save_check_odg_splice;
mod save_check_remaining;
mod save_check_splice;
mod save_disk;
mod scale_follow;
mod screen_tip;
mod select;
mod setf_edit;
mod shadow_theme;
mod shape_places;
mod shape_reports;
mod shapedata;
mod shapedata_cost;
mod shapedata_files;
mod shapedata_forms;
mod shapedata_menus;
mod shapedata_sets;
mod shapedata_sets_files;
mod shapeops;
mod shapeops_cases;
mod shapeops_fit;
mod shapeops_hostile;
mod shapeops_join;
mod shapeops_join_trim_hostile;
mod shapeops_offset;
mod shapeops_offset_fit_cases;
mod shapeops_offset_fit_hostile;
mod shapeops_offset_memory;
mod shapeops_trim;
mod shapeops_trim_memory;
mod sheet_cross_pages;
mod sheet_files;
mod sheet_files_world;
mod sheet_hostile;
mod sheet_model;
mod sheet_places;
mod sheet_places_writers;
mod sheet_read;
mod sheet_rows;
mod sheet_unsaved;
mod sheet_write;
mod sketch_cmd;
mod sketch_paper;
mod sketch_percent;
mod snap;
mod snap_adoption;
mod snap_commands;
mod snap_drop_points;
mod snap_glue;
mod snap_hand_mutants;
mod snap_kept_reads;
mod snap_library_settings;
mod snap_reads;
mod snap_repin;
mod snap_review_fixes;
mod snap_review_mutants;
mod snap_review_turned;
mod snap_review_words;
mod snap_strength;
mod snap_turned_sides;
mod software_icons;
mod software_notation;
mod software_systems;
mod solution_prolog;
mod stacked_rounding;
mod stencil_copy;
mod stencil_extras;
mod stencil_file_metadata;
mod stencil_hostile;
mod stencil_instances;
mod stencil_kept_text;
mod stencil_line_pins;
mod stencil_meta;
mod stencil_on_demand;
mod stencil_open;
mod stencil_pattern;
mod stencil_quick;
mod stencil_relationship_default;
mod stencil_reopen;
mod stencil_search;
mod stencil_series;
mod stencil_shared;
mod stencil_xfunc;
mod stencils2_bpmn;
mod stencils2_c4;
mod stencils2_chen;
mod stencils2_cloud;
mod stencils2_computers;
mod stencils2_crows_foot;
mod stencils2_embellishments;
mod stencils2_network;
mod stencils2_support;
mod stencils2_uml_activity;
mod stencils2_uml_class;
mod stencils2_uml_component;
mod stencils2_uml_sequence;
mod stencils2_uml_state;
mod stencils2_uml_usecase;
mod stencils_awaited;
mod stencils_in_drawings;
mod style_ids;
mod svg_import;
mod swimlane;
mod swimlane_cells;
mod swimlane_direction;
mod swimlane_files;
mod swimlane_hostile;
mod swimlane_template;
mod tabs_inner;
mod tabs_slots;
mod template;
mod templates_wait;
mod text;
mod text_block;
mod text_box;
mod text_copy;
mod text_dialog;
mod text_direction_files;
mod text_ext;
mod text_rows;
mod theme;
mod theme_allow;
mod theme_bare;
mod theme_book;
mod theme_color;
mod theme_color_cost;
mod theme_color_files;
mod theme_color_parts;
mod theme_color_sets;
mod theme_colors_custom;
mod theme_cost;
mod theme_drop_cells;
mod theme_effects;
mod theme_embellishment;
mod theme_file;
mod theme_master_links;
mod theme_new_shapes;
mod theme_orphan;
mod theme_remove;
mod theme_sample;
mod theme_schemes;
mod theme_style_effects;
mod theme_text_on_fill;
mod uml_relationship_routes;
mod undo_labels;
mod undo_selection;
mod unpaged_readers;
mod unsaved_cost;
mod unsaved_geometry;
mod unsaved_geometry_more;
mod unsaved_layers;
mod unsaved_locks;
mod unsaved_readers;
mod unsaved_readers_cost;
mod unsaved_rule;
mod valve_report;
mod vertices;
mod view_undo;
mod vsdx_embedded_peak;
mod vsdx_held_parts;
mod vsdx_language_cells;
mod vsdx_master_pictures;
mod vsdx_memory;
mod vsdx_save_peak;
mod vsdx_str_foreign;
mod vsdx_string_units;
mod vsdx_text_units;
mod wholeglue_group;
mod window_settings;
mod wireframes;

use diacraft_doc::Document;
use diacraft_engine::{EngineError, Session};
use serde_json::{Value, json};

// Editing fixtures have a fixed US landscape coordinate system. Tests of New execute the command itself.
pub use diacraft_testkit::fixtures::blank_document;

/// The fixture session of the editing tests: a fixed US landscape page and no file, on **a memory budget of its own** (the tests of this binary run in one process, and a read of one would
/// be charged to the others).
pub fn blank_session() -> Session {
    diacraft_testkit::fixtures::landscape_session_on(diacraft_engine::memory::Budget::private())
}

/// Everything a command may change, taken before and after to compare: a command that fails must
/// leave all of it as it was.
#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    pub document: Option<Document>,
    pub undo_steps: usize,
    pub redo_steps: usize,
    pub next_undo: Option<String>,
    pub next_redo: Option<String>,
    pub revision: u64,
    pub journal: Vec<(String, Value)>,
    /// The file the document was opened from: its path and its bytes.
    pub source: Option<(std::path::PathBuf, Vec<u8>)>,
}

pub fn snapshot(s: &Session) -> Snapshot {
    let history = s.history();
    Snapshot {
        document: s.document().cloned(),
        undo_steps: history.map_or(0, |h| h.undo_len()),
        redo_steps: history.map_or(0, |h| h.redo_len()),
        next_undo: history.and_then(|h| h.next_undo_label()).map(str::to_owned),
        next_redo: history.and_then(|h| h.next_redo_label()).map(str::to_owned),
        revision: s.revision(),
        journal: s.journal().to_vec(),
        source: s.source().map(|f| (f.path().to_path_buf(), f.bytes().to_vec())),
    }
}

/// The page names of the session's document, in order.
pub fn page_names(s: &Session) -> Vec<String> {
    s.document().map(|d| d.pages.iter().map(|p| p.name.to_string()).collect()).unwrap_or_default()
}

/// Runs a command that must succeed.
pub fn run(s: &mut Session, id: &str, params: Value) -> Value {
    let _legacy = legacy_for(&params);
    s.execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"))
}

/// A test of an operation on a known box opts in to a legacy shape by its own id, `legacy.<old id>` (`synthetic::legacy`), read for the call that names it alone: every other id is the
/// shipped one. A test that runs a command itself holds this for the call.
pub fn legacy_for(params: &Value) -> Option<diacraft_engine::stencil::synthetic::Installed> {
    let named = |m: &str| m.starts_with("legacy.") || m.starts_with("Legacy ");
    params["master"].as_str().is_some_and(named).then(diacraft_engine::stencil::synthetic::legacy::install)
}

/// A session with a document of two pages, "Baseline" and "Second", made by two edits, so undo has
/// a step beneath the one a test makes.
pub fn session_with_history() -> Session {
    let mut s = blank_session();
    run(&mut s, "page.rename", json!({"id": 1, "name": "Baseline"}));
    run(&mut s, "page.add", json!({"name": "Second"}));
    s
}

/// The invariants of a session after any call, however hostile: a valid document, a history within
/// its limit and a journal within its bound.
pub fn check_session(s: &Session) -> Result<(), String> {
    if let Some(doc) = s.document() {
        doc.validate().map_err(|e| format!("the document is invalid: {e}"))?;
    }
    if let Some(h) = s.history() {
        if h.undo_len() > h.limit() || h.redo_len() > h.limit() {
            return Err(format!("history holds {} undo and {} redo steps over its limit {}", h.undo_len(), h.redo_len(), h.limit()));
        }
    } else if s.document().is_some() {
        return Err("a document without a history".into());
    }
    if s.journal().len() > diacraft_engine::JOURNAL_LIMIT {
        return Err(format!("the journal shows {} entries", s.journal().len()));
    }
    // What the journal actually holds in memory, not only what `journal()` shows of it.
    let log = s.journal_log();
    if log.held_len() > diacraft_engine::JOURNAL_LIMIT + diacraft_engine::JOURNAL_SLACK {
        return Err(format!("the journal holds {} entries in memory", log.held_len()));
    }
    // Over the byte budget only as a lone newest entry, which is always kept.
    if log.held_bytes() > diacraft_engine::JOURNAL_MAX_BYTES && log.held_len() > 1 {
        return Err(format!("the journal holds {} bytes in {} entries", log.held_bytes(), log.held_len()));
    }
    Ok(())
}

/// The message of a `BadParams` error; any other error fails the test.
pub fn bad_params_msg(e: &EngineError) -> &str {
    match e {
        EngineError::BadParams { msg, .. } => msg,
        other => panic!("expected BadParams, got {other:?}"),
    }
}
mod scenejson_open;
mod scenejson_pages;
mod scenejson_report;
