//! The every-command sweeps. Each registered command is run in each state of a session with empty,
//! missing and hostile parameters: it must never panic, must leave the session valid, and an error
//! must leave it exactly as it was.
//!
//! The sweeps classify the registry in tables below (what `{}` does, what runs without a document,
//! what undo takes back). A command in none of a table fails its sweep, so a new command has to be
//! looked at, not skipped.

use std::collections::HashSet;

use diacraft_engine::draw::actions::{Behaviour, RowBehaviour, testing};
use diacraft_engine::{EngineError, Session, command_specs, find_command, param_keys};
use diacraft_testkit::strategies::junk_values;
use serde_json::{Value, json};

use crate::{blank_session, check_session, run, session_with_history, snapshot};

/// What `{}` does to a command in a session that has a document, both undo and redo steps and
/// nothing else special.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WithEmptyParams {
    Succeeds,
    NeedsParams,
    /// Refused as a failure, not as bad parameters: the command works on a file that this session's drawing does not have yet.
    NeedsAFile,
    /// Not enabled: it has nothing to work on yet (a paste with nothing on the clipboard).
    NothingYet,
    /// Refused as a failure: with no shapes named a copy takes the page's, and this session's page has none.
    NeedsShapes,
}

const EMPTY_PARAMS: &[(&str, WithEmptyParams)] = &[
    ("app.version", WithEmptyParams::Succeeds),
    ("document.inspect", WithEmptyParams::Succeeds),
    ("document.properties", WithEmptyParams::Succeeds),
    ("document.set_properties", WithEmptyParams::Succeeds),
    ("document.next_format", WithEmptyParams::NeedsParams),
    ("document.next_formatting", WithEmptyParams::Succeeds),
    ("document.sketch", WithEmptyParams::NeedsParams),
    // Compare Drawings: the other drawing must be named.
    ("drawing.compare", WithEmptyParams::NeedsParams),
    ("file.new", WithEmptyParams::Succeeds),
    ("file.open", WithEmptyParams::NeedsParams),
    ("file.export", WithEmptyParams::NeedsParams),
    ("file.print", WithEmptyParams::NeedsParams),
    ("file.print_preview", WithEmptyParams::Succeeds),
    ("file.print_header_footer", WithEmptyParams::Succeeds),
    ("file.set_print_header_footer", WithEmptyParams::Succeeds),
    ("file.save", WithEmptyParams::NeedsAFile),
    ("file.save_as", WithEmptyParams::NeedsParams),
    // With no path it asks about the drawing's own file, as `file.save` does, which a new drawing does not have.
    ("file.check_compatibility", WithEmptyParams::NeedsAFile),
    ("file.status", WithEmptyParams::Succeeds),
    ("edit.undo", WithEmptyParams::Succeeds),
    ("edit.redo", WithEmptyParams::Succeeds),
    ("page.add", WithEmptyParams::Succeeds),
    // The first page that is not a background is copied.
    ("page.duplicate", WithEmptyParams::Succeeds),
    ("page.rename", WithEmptyParams::NeedsParams),
    ("page.presets", WithEmptyParams::Succeeds),
    ("page.setup", WithEmptyParams::Succeeds),
    ("page.size", WithEmptyParams::NeedsParams),
    ("page.orientation", WithEmptyParams::NeedsParams),
    ("page.scale", WithEmptyParams::NeedsParams),
    ("page.units", WithEmptyParams::NeedsParams),
    ("page.paper", WithEmptyParams::NeedsParams),
    ("page.auto_size", WithEmptyParams::NeedsParams),
    // The first page that is not a background is fitted to its shapes; a page with none is left as it is, and the answer says so.
    ("page.fit_to_drawing", WithEmptyParams::Succeeds),
    ("page.type", WithEmptyParams::NeedsParams),
    ("page.background", WithEmptyParams::NeedsParams),
    // The page designs: each change names a design or the words of a title.
    ("page.designs", WithEmptyParams::Succeeds),
    ("page.design_background", WithEmptyParams::NeedsParams),
    ("page.design_background_color", WithEmptyParams::NeedsParams),
    ("page.design_border", WithEmptyParams::NeedsParams),
    ("page.design_title", WithEmptyParams::NeedsParams),
    // Not enabled in a drawing of one page: there is nothing to delete or to put in another place.
    ("page.delete", WithEmptyParams::NothingYet),
    ("page.move", WithEmptyParams::NothingYet),
    ("command.batch", WithEmptyParams::NeedsParams),
    ("stencil.list", WithEmptyParams::Succeeds),
    ("stencil.open", WithEmptyParams::NeedsParams),
    ("stencil.close", WithEmptyParams::NeedsParams),
    ("stencil.copy", WithEmptyParams::NeedsParams),
    ("stencil.search", WithEmptyParams::NeedsParams),
    ("stencil.quick", WithEmptyParams::Succeeds),
    ("stencil.add_quick", WithEmptyParams::NeedsParams),
    ("stencil.remove_quick", WithEmptyParams::NeedsParams),
    ("stencil.reset", WithEmptyParams::NeedsParams),
    ("stencil.icon", WithEmptyParams::NeedsParams),
    ("shape.drop", WithEmptyParams::NeedsParams),
    ("shape.move", WithEmptyParams::NeedsParams),
    ("shape.resize", WithEmptyParams::NeedsParams),
    ("shape.delete", WithEmptyParams::NeedsParams),
    ("shape.screen_tip", WithEmptyParams::NeedsParams),
    ("shape.set_screen_tip", WithEmptyParams::NeedsParams),
    ("shape.set_text", WithEmptyParams::NeedsParams),
    ("connector.add", WithEmptyParams::NeedsParams),
    ("connector.reconnect", WithEmptyParams::NeedsParams),
    ("connector.reverse_ends", WithEmptyParams::NeedsParams),
    ("connector.autoconnect", WithEmptyParams::NeedsParams),
    ("connector.neighbour", WithEmptyParams::NeedsParams),
    ("connector.style", WithEmptyParams::NeedsParams),
    ("connector.edit_path", WithEmptyParams::NeedsParams),
    ("connector.reroute", WithEmptyParams::NeedsParams),
    ("connector.reset", WithEmptyParams::NeedsParams),
    ("connector.line_jumps", WithEmptyParams::NeedsParams),
    // The connector is named: the empty call is refused in words.
    ("connector.path", WithEmptyParams::NeedsParams),
    ("shape.rotate", WithEmptyParams::NeedsParams),
    ("shape.flip", WithEmptyParams::NeedsParams),
    ("shape.order", WithEmptyParams::NeedsParams),
    ("shape.align", WithEmptyParams::NeedsParams),
    ("shape.format", WithEmptyParams::NeedsParams),
    ("text.format", WithEmptyParams::NeedsParams),
    // The Text dialog's values of the shapes named.
    ("text.settings", WithEmptyParams::NeedsParams),
    ("text.copy", WithEmptyParams::NeedsParams),
    // The list of DiaCraft's own line ends and dash styles needs nothing and no document.
    ("shape.line_styles", WithEmptyParams::Succeeds),
    ("shape.formatting", WithEmptyParams::NeedsParams),
    // The gradient, the shadow and the Quick Styles name the shapes they work on.
    ("shape.gradient", WithEmptyParams::NeedsParams),
    ("shape.shadow", WithEmptyParams::NeedsParams),
    // The sketch names the shapes it works on.
    ("shape.sketch", WithEmptyParams::NeedsParams),
    // The other five effects name the shapes they work on.
    ("shape.reflection", WithEmptyParams::NeedsParams),
    ("shape.glow", WithEmptyParams::NeedsParams),
    ("shape.soft_edges", WithEmptyParams::NeedsParams),
    ("shape.bevel", WithEmptyParams::NeedsParams),
    ("shape.rotation_3d", WithEmptyParams::NeedsParams),
    ("shape.quick_style", WithEmptyParams::NeedsParams),
    ("shape.quick_styles", WithEmptyParams::NeedsParams),
    ("edit.copy", WithEmptyParams::NeedsShapes),
    // With no shapes named it takes the page's, as edit.copy does.
    ("edit.copy_drawio", WithEmptyParams::NeedsShapes),
    ("edit.find", WithEmptyParams::NeedsParams),
    ("edit.replace", WithEmptyParams::NeedsParams),
    ("edit.cut", WithEmptyParams::NeedsParams),
    ("edit.paste", WithEmptyParams::NothingYet),
    // Not enabled until a window has received another program's data.
    ("edit.paste_external", WithEmptyParams::NothingYet),
    // The link's address is named.
    ("edit.paste_hyperlink", WithEmptyParams::NeedsParams),
    ("shape.duplicate", WithEmptyParams::NeedsParams),
    ("shape.transfer_page", WithEmptyParams::NeedsParams),
    ("shape.group", WithEmptyParams::NeedsParams),
    ("shape.ungroup", WithEmptyParams::NeedsParams),
    ("shape.convert_to_group", WithEmptyParams::NeedsParams),
    ("shape.add_to_group", WithEmptyParams::NeedsParams),
    ("shape.remove_from_group", WithEmptyParams::NeedsParams),
    ("shape.change", WithEmptyParams::NeedsParams),
    ("shape.union", WithEmptyParams::NeedsParams),
    ("shape.combine", WithEmptyParams::NeedsParams),
    ("shape.fragment", WithEmptyParams::NeedsParams),
    ("shape.intersect", WithEmptyParams::NeedsParams),
    ("shape.subtract", WithEmptyParams::NeedsParams),
    ("shape.join", WithEmptyParams::NeedsParams),
    ("shape.trim", WithEmptyParams::NeedsParams),
    ("shape.offset", WithEmptyParams::NeedsParams),
    ("shape.fit_curve", WithEmptyParams::NeedsParams),
    ("text.box", WithEmptyParams::NeedsParams),
    ("shape.draw", WithEmptyParams::NeedsParams),
    ("shape.close", WithEmptyParams::NeedsParams),
    // Edit Points name the shape, its section and its row.
    ("shape.vertices", WithEmptyParams::NeedsParams),
    ("shape.vertex_move", WithEmptyParams::NeedsParams),
    ("shape.vertex_add", WithEmptyParams::NeedsParams),
    ("shape.vertex_delete", WithEmptyParams::NeedsParams),
    ("shape.segment_bend", WithEmptyParams::NeedsParams),
    ("shape.arc_eccentricity", WithEmptyParams::NeedsParams),
    ("select.by_type", WithEmptyParams::NeedsParams),
    ("select.by_region", WithEmptyParams::NeedsParams),
    ("select.choices", WithEmptyParams::Succeeds),
    ("text.block", WithEmptyParams::NeedsParams),
    ("text.block_move", WithEmptyParams::NeedsParams),
    ("text.block_resize", WithEmptyParams::NeedsParams),
    ("text.block_rotate", WithEmptyParams::NeedsParams),
    ("theme.list", WithEmptyParams::Succeeds),
    ("theme.apply", WithEmptyParams::NeedsParams),
    // A variant is a variant of a theme the page has, and this drawing has none.
    ("theme.variant", WithEmptyParams::NothingYet),
    ("theme.color_set", WithEmptyParams::NeedsParams),
    // As a variant: a scheme's effects or connectors go to a page that has a theme, and this drawing has none.
    ("theme.effects", WithEmptyParams::NothingYet),
    ("theme.connectors", WithEmptyParams::NothingYet),
    ("theme.embellishment", WithEmptyParams::NothingYet),
    // The person's setting: told without `on`, with or without a drawing.
    ("theme.apply_to_new_shapes", WithEmptyParams::Succeeds),
    ("theme.colors", WithEmptyParams::Succeeds),
    ("theme.preview", WithEmptyParams::NeedsParams),
    ("theme.colors_new", WithEmptyParams::NothingYet),
    ("theme.colors_edit", WithEmptyParams::NothingYet),
    ("theme.colors_duplicate", WithEmptyParams::NothingYet),
    ("theme.colors_delete", WithEmptyParams::NothingYet),
    ("shape.place", WithEmptyParams::NeedsParams),
    ("shape.pin", WithEmptyParams::NeedsParams),
    ("shape.size", WithEmptyParams::NeedsParams),
    ("shape.set_end", WithEmptyParams::NeedsParams),
    ("shape.set_length", WithEmptyParams::NeedsParams),
    ("shape.placement", WithEmptyParams::NeedsParams),
    // A query of the edges of the shapes named.
    ("shape.connection_edges", WithEmptyParams::NeedsParams),
    // Doubles or halves the connection points of the shapes named.
    ("shape.connection_points", WithEmptyParams::NeedsParams),
    // The Behavior dialog's Placement tab.
    ("shape.behavior", WithEmptyParams::NeedsParams),
    ("shape.set_behavior", WithEmptyParams::NeedsParams),
    ("shape.protection", WithEmptyParams::NeedsParams),
    ("shape.protect", WithEmptyParams::NeedsParams),
    ("shape.allow_themes", WithEmptyParams::NeedsParams),
    ("shape.remove_theme", WithEmptyParams::NeedsParams),
    ("sample.list", WithEmptyParams::Succeeds),
    ("template.list", WithEmptyParams::Succeeds),
    ("snap.settings", WithEmptyParams::Succeeds),
    // Naming no option changes nothing, which is no step and no error.
    ("snap.set", WithEmptyParams::Succeeds),
    ("snap.at", WithEmptyParams::NeedsParams),
    ("guide.add", WithEmptyParams::NeedsParams),
    ("guide.move", WithEmptyParams::NeedsParams),
    ("guide.delete", WithEmptyParams::NeedsParams),
    ("guide.list", WithEmptyParams::Succeeds),
    // A layer is named, a shape is named, a layer or the unreferenced ones are named: the empty call is refused in words.
    ("layer.list", WithEmptyParams::Succeeds),
    ("layer.add", WithEmptyParams::NeedsParams),
    ("layer.set", WithEmptyParams::NeedsParams),
    ("layer.assign", WithEmptyParams::NeedsParams),
    ("layer.delete", WithEmptyParams::NeedsParams),
    // A container: the gallery takes nothing and an empty container is dropped at the middle of the page; the others name the containers or shapes they work on.
    ("container.styles", WithEmptyParams::Succeeds),
    ("container.add", WithEmptyParams::Succeeds),
    ("container.info", WithEmptyParams::NeedsParams),
    ("container.style", WithEmptyParams::NeedsParams),
    ("container.heading", WithEmptyParams::NeedsParams),
    ("container.margin", WithEmptyParams::NeedsParams),
    ("container.fit", WithEmptyParams::NeedsParams),
    ("container.auto_resize", WithEmptyParams::NeedsParams),
    ("container.lock", WithEmptyParams::NeedsParams),
    ("container.disband", WithEmptyParams::NeedsParams),
    ("container.select_contents", WithEmptyParams::NeedsParams),
    ("container.add_member", WithEmptyParams::NeedsParams),
    ("list.info", WithEmptyParams::NeedsParams),
    ("list.insert", WithEmptyParams::NeedsParams),
    ("list.reorder", WithEmptyParams::NeedsParams),
    ("container.attach_edge", WithEmptyParams::NeedsParams),
    // The swimlanes: a structure of three lanes is made from nothing and the page is read for its structures; the others name the lane, the phase or the orientation they work on.
    ("swimlane.info", WithEmptyParams::Succeeds),
    ("swimlane.create", WithEmptyParams::Succeeds),
    ("swimlane.insert", WithEmptyParams::NeedsParams),
    ("swimlane.insert_phase", WithEmptyParams::NeedsParams),
    ("swimlane.move", WithEmptyParams::NeedsParams),
    ("swimlane.resize", WithEmptyParams::NeedsParams),
    ("swimlane.orientation", WithEmptyParams::NeedsParams),
    ("swimlane.direction", WithEmptyParams::NeedsParams),
    ("swimlane.rotate_label", WithEmptyParams::NeedsParams),
    ("swimlane.style", WithEmptyParams::NeedsParams),
    // A shape is named: the empty call is refused in words. The choices of the Field dialog and the update of every field take nothing.
    ("insert.picture", WithEmptyParams::NeedsParams),
    ("hyperlink.set", WithEmptyParams::NeedsParams),
    ("hyperlink.add", WithEmptyParams::NeedsParams),
    ("hyperlink.list", WithEmptyParams::NeedsParams),
    ("hyperlink.follow", WithEmptyParams::NeedsParams),
    // The comments: a comment needs its text and a reply, an edit and a delete name the comment; the list, the steps, the markers and the author take nothing.
    ("comment.add", WithEmptyParams::NeedsParams),
    ("comment.reply", WithEmptyParams::NeedsParams),
    ("comment.edit", WithEmptyParams::NeedsParams),
    ("comment.delete", WithEmptyParams::NeedsParams),
    ("comment.list", WithEmptyParams::Succeeds),
    ("comment.markers", WithEmptyParams::Succeeds),
    ("comment.next", WithEmptyParams::Succeeds),
    ("comment.previous", WithEmptyParams::Succeeds),
    ("comment.author", WithEmptyParams::Succeeds),
    // The Shape Data of a shape: a shape is named, and the empty call is refused in words; the types take nothing.
    ("shapedata.list", WithEmptyParams::NeedsParams),
    ("shapedata.set", WithEmptyParams::NeedsParams),
    ("shapedata.define", WithEmptyParams::NeedsParams),
    ("shapedata.types", WithEmptyParams::Succeeds),
    // Shape data sets: a set is named, and the empty call is refused in words; the list takes nothing.
    ("shapedata.sets", WithEmptyParams::Succeeds),
    ("shapedata.set_add", WithEmptyParams::NeedsParams),
    ("shapedata.set_rename", WithEmptyParams::NeedsParams),
    ("shapedata.set_define", WithEmptyParams::NeedsParams),
    ("shapedata.set_delete", WithEmptyParams::NeedsParams),
    ("shapedata.set_apply", WithEmptyParams::NeedsParams),
    // Alt text: a shape and a master are named, and the empty call is refused in words; the page's reads the first page that is not a background; the check takes nothing.
    ("shape.alt_text", WithEmptyParams::NeedsParams),
    ("page.alt_text", WithEmptyParams::Succeeds),
    ("master.alt_text", WithEmptyParams::NeedsParams),
    ("review.check_accessibility", WithEmptyParams::Succeeds),
    // Diagram validation: the check, the issues and the rule sets take nothing; an ignore needs an issue, which a drawing with no check has none of, and a stop needs one that is ignored.
    ("process.check_diagram", WithEmptyParams::Succeeds),
    ("process.issues", WithEmptyParams::Succeeds),
    ("process.ignore_issue", WithEmptyParams::NothingYet),
    ("process.stop_ignoring_issue", WithEmptyParams::NothingYet),
    ("process.ignore_rule", WithEmptyParams::NothingYet),
    ("process.stop_ignoring_rule", WithEmptyParams::NothingYet),
    ("process.show_ignored", WithEmptyParams::NeedsParams),
    ("process.rule_sets", WithEmptyParams::Succeeds),
    ("process.rule_set_enable", WithEmptyParams::NeedsParams),
    ("process.import_rules", WithEmptyParams::NeedsParams),
    ("process.issue_shapes", WithEmptyParams::NothingYet),
    // The callouts: the gallery takes nothing, and a callout with no shape and no place is one tied to nothing in the middle of the page; the others name a shape.
    ("callout.styles", WithEmptyParams::Succeeds),
    ("callout.insert", WithEmptyParams::Succeeds),
    ("callout.attach", WithEmptyParams::NeedsParams),
    ("callout.detach", WithEmptyParams::NeedsParams),
    ("callout.list", WithEmptyParams::NeedsParams),
    ("callout.fields", WithEmptyParams::NeedsParams),
    // The Schedule stencils' builders name the shape they build.
    ("calendar.configure", WithEmptyParams::NeedsParams),
    ("gantt.chart", WithEmptyParams::NeedsParams),
    ("gantt.task", WithEmptyParams::NeedsParams),
    ("timeline.configure", WithEmptyParams::NeedsParams),
    ("text.insert_field", WithEmptyParams::NeedsParams),
    ("text.field_choices", WithEmptyParams::Succeeds),
    ("text.field_sample", WithEmptyParams::NeedsParams),
    ("text.update_fields", WithEmptyParams::Succeeds),
    ("text.insert", WithEmptyParams::NeedsParams),
    ("window.settings", WithEmptyParams::Succeeds),
    // Naming no setting changes nothing, which is no step and no error.
    ("window.settings.set", WithEmptyParams::Succeeds),
    ("autoconnect.settings", WithEmptyParams::Succeeds),
    // The box must be named.
    ("autoconnect.set", WithEmptyParams::NeedsParams),
    // Re-Layout Page, Auto Space and the page breaks: the three that work on shapes are not enabled in a drawing with none, and the settings of a page are read with
    // `{}`; what a space or a box is to be must be named.
    ("page.relayout", WithEmptyParams::NothingYet),
    ("page.layout", WithEmptyParams::Succeeds),
    ("shape.autospace", WithEmptyParams::NothingYet),
    ("shape.rotate_diagram", WithEmptyParams::NothingYet),
    ("page.spacing", WithEmptyParams::NeedsParams),
    ("page.avoid_page_breaks", WithEmptyParams::NeedsParams),
    // The page's routing: the settings are read with `{}`, and what a call sets must be named: the empty call is refused in words.
    ("page.routing", WithEmptyParams::Succeeds),
    ("page.set_routing", WithEmptyParams::NeedsParams),
    // Ruler & Grid: the settings are read with `{}`, and the empty call to set them is refused in words.
    ("page.ruler_grid_settings", WithEmptyParams::Succeeds),
    ("page.ruler_grid", WithEmptyParams::NeedsParams),
    ("shape.move_off_page_breaks", WithEmptyParams::NothingYet),
    ("page.breaks", WithEmptyParams::Succeeds),
    ("page_breaks.settings", WithEmptyParams::Succeeds),
    ("page_breaks.set", WithEmptyParams::NeedsParams),
    // The Organization Chart: the chart is read with `{}`; the layouts of a whole chart are not enabled in a drawing with no position; the others name a position.
    ("orgchart.import", WithEmptyParams::NeedsParams),
    ("orgchart.info", WithEmptyParams::Succeeds),
    ("orgchart.layout", WithEmptyParams::NothingYet),
    ("orgchart.relayout", WithEmptyParams::NothingYet),
    ("orgchart.arrange", WithEmptyParams::NeedsParams),
    ("orgchart.link", WithEmptyParams::NeedsParams),
    ("orgchart.picture_set", WithEmptyParams::NeedsParams),
    ("orgchart.picture_delete", WithEmptyParams::NeedsParams),
    ("orgchart.picture_hide", WithEmptyParams::NeedsParams),
    // The style families: the list is read with `{}`; a change of style is not enabled in a drawing with no position.
    ("orgchart.styles", WithEmptyParams::Succeeds),
    ("orgchart.change_style", WithEmptyParams::NothingYet),
    // A choice of family is made on a page with no position too, so the command is enabled with a drawing and asks for its family.
    ("orgchart.change_family", WithEmptyParams::NeedsParams),
    // The ShapeSheet's queries: each names the sheet it reads, and the empty call is refused in words.
    ("sheet.read", WithEmptyParams::NeedsParams),
    ("sheet.cell", WithEmptyParams::NeedsParams),
    ("sheet.sections", WithEmptyParams::NeedsParams),
    ("sheet.evaluate", WithEmptyParams::NeedsParams),
    ("sheet.set_cell", WithEmptyParams::NeedsParams),
    ("sheet.set_cells", WithEmptyParams::NeedsParams),
    // The ShapeSheet's rows and sections: each names the sheet and the section, and the empty call is refused in words.
    ("sheet.add_row", WithEmptyParams::NeedsParams),
    ("sheet.delete_row", WithEmptyParams::NeedsParams),
    ("sheet.add_section", WithEmptyParams::NeedsParams),
    ("sheet.delete_section", WithEmptyParams::NeedsParams),
    // A shape's own menu: the shape is named, and the item, and the empty call is refused in words.
    ("shape.actions", WithEmptyParams::NeedsParams),
    ("shape.run_action", WithEmptyParams::NeedsParams),
    ("shape.restore_default_size", WithEmptyParams::NeedsParams),
    ("shape.controls", WithEmptyParams::NeedsParams),
    ("shape.move_control", WithEmptyParams::NeedsParams),
    // The data graphics: the lists run with nothing; a design and shapes must be named.
    // The data sets: the list runs with nothing; the others need a data set, which this drawing does not hold. A file is named by an import and a preview of one.
    ("data.import", WithEmptyParams::NeedsParams),
    ("data.preview", WithEmptyParams::NeedsParams),
    ("data.sets", WithEmptyParams::Succeeds),
    ("data.rows", WithEmptyParams::NothingYet),
    ("data.set", WithEmptyParams::NothingYet),
    ("data.columns", WithEmptyParams::NothingYet),
    ("data.view", WithEmptyParams::NothingYet),
    ("data.link", WithEmptyParams::NothingYet),
    ("data.unlink", WithEmptyParams::NothingYet),
    ("data.autolink", WithEmptyParams::NothingYet),
    ("data.create_shapes", WithEmptyParams::NothingYet),
    ("data.refresh", WithEmptyParams::NothingYet),
    ("data.configure_refresh", WithEmptyParams::NothingYet),
    ("data.refresh_status", WithEmptyParams::NothingYet),
    ("data.conflicts", WithEmptyParams::NothingYet),
    ("data.resolve", WithEmptyParams::NothingYet),
    ("data_graphic.designs", WithEmptyParams::Succeeds),
    // Apply after Linking Data to Shapes: with no `on` the setting is switched.
    ("data_graphic.after_link", WithEmptyParams::Succeeds),
    ("data_graphic.apply", WithEmptyParams::NeedsParams),
    ("data_graphic.remove", WithEmptyParams::NeedsParams),
    ("data_graphic.legend", WithEmptyParams::NeedsParams),
    ("data_graphic.list", WithEmptyParams::Succeeds),
    // The definitions of data graphics: a definition names its items, and every other command names its definition.
    ("data_graphic.define", WithEmptyParams::NeedsParams),
    ("data_graphic.edit", WithEmptyParams::NeedsParams),
    ("data_graphic.item", WithEmptyParams::NeedsParams),
    ("data_graphic.item_delete", WithEmptyParams::NeedsParams),
    ("data_graphic.item_move", WithEmptyParams::NeedsParams),
    // The gallery's tile menu: each names its data graphic.
    ("data_graphic.rename", WithEmptyParams::NeedsParams),
    ("data_graphic.duplicate", WithEmptyParams::NeedsParams),
    ("data_graphic.delete", WithEmptyParams::NeedsParams),
    // The Data Graphic Fields pane: the list runs with nothing, and a tick or a move names its field.
    ("data_graphic.fields", WithEmptyParams::Succeeds),
    ("data_graphic.field", WithEmptyParams::NeedsParams),
    ("data_graphic.position", WithEmptyParams::NeedsParams),
    // Shape reports: the list runs with nothing; a run must name its report.
    ("report.list", WithEmptyParams::Succeeds),
    ("report.run", WithEmptyParams::NeedsParams),
    // A report written to a CSV file: it names its report and its file.
    ("report.export", WithEmptyParams::NeedsParams),
    // The garden and the panel: Repeat Plants names its plant and its block; the panel query answers for every page with nothing named.
    ("garden.repeat", WithEmptyParams::NeedsParams),
    ("panel.inspect", WithEmptyParams::Succeeds),
    // The help queries: a search names its words and a topic its id, and the list of topics needs nothing and no drawing.
    ("help.search", WithEmptyParams::NeedsParams),
    ("help.topic", WithEmptyParams::NeedsParams),
    ("help.topics", WithEmptyParams::Succeeds),
];

/// The commands that are enabled in a session with no document.
const RUNS_WITHOUT_A_DOCUMENT: &[&str] = &[
    "app.version",
    "file.new",
    "stencil.list",
    "stencil.search",
    "stencil.quick",
    "page.presets",
    "page.designs",
    "theme.list",
    "theme.apply_to_new_shapes",
    "template.list",
    "sample.list",
    "comment.author",
    "orgchart.styles",
    "data_graphic.designs",
    "report.list",
    "shape.line_styles",
    "help.search",
    "help.topic",
    "help.topics",
];

/// The commands that are enabled in a session with no document and still need params, so `{}` is refused as bad params and not as disabled.
const NEEDS_PARAMS_WITHOUT_A_DOCUMENT: &[&str] =
    &["file.open", "stencil.open", "stencil.close", "stencil.search", "stencil.icon", "help.search", "help.topic"];

/// A command that only reads: it changes nothing and is not journaled.
const QUERIES: &[&str] = &[
    "app.version",
    "document.inspect",
    "document.properties",
    "document.next_formatting",
    "drawing.compare",
    "file.print_preview",
    "file.print_header_footer",
    "file.status",
    "file.check_compatibility",
    "shape.formatting",
    "shape.line_styles",
    "shape.vertices",
    "shape.quick_styles",
    "report.list",
    "text.settings",
    "text.copy",
    "stencil.list",
    "stencil.search",
    "stencil.quick",
    "stencil.icon",
    "page.presets",
    "page.designs",
    "page.setup",
    "text.block",
    "theme.list",
    "theme.colors",
    "theme.preview",
    "theme.apply_to_new_shapes",
    "shape.placement",
    "shape.behavior",
    "shape.screen_tip",
    "shape.protection",
    "shape.connection_edges",
    "shape.controls",
    "template.list",
    "sample.list",
    "snap.settings",
    "snap.at",
    "guide.list",
    "layer.list",
    "container.styles",
    "container.info",
    "container.select_contents",
    "swimlane.info",
    "list.info",
    "hyperlink.list",
    "hyperlink.follow",
    "comment.list",
    "comment.next",
    "comment.previous",
    "comment.author",
    "shapedata.list",
    "shapedata.types",
    "shapedata.sets",
    "shape.actions",
    "review.check_accessibility",
    "process.issues",
    "process.rule_sets",
    "process.issue_shapes",
    "callout.styles",
    "callout.list",
    "text.field_choices",
    "text.field_sample",
    "window.settings",
    "autoconnect.settings",
    "page.layout",
    "page.routing",
    "page.ruler_grid_settings",
    "page.breaks",
    "page_breaks.settings",
    "orgchart.info",
    "orgchart.styles",
    "sheet.read",
    "sheet.cell",
    "sheet.sections",
    "sheet.evaluate",
    "connector.neighbour",
    "connector.path",
    "select.by_type",
    "select.by_region",
    "select.choices",
    "edit.find",
    "data_graphic.designs",
    "data_graphic.list",
    "data_graphic.fields",
    "data.sets",
    "data.rows",
    "data.preview",
    "data.refresh_status",
    "data.conflicts",
    "panel.inspect",
    "help.search",
    "help.topic",
    "help.topics",
];

/// Commands that change the document without being an undo step, with the reason. A command that is
/// neither here, in `QUERIES` nor in `undoable_samples` fails `every_command_undoes_exactly`.
const EXCLUDED: &[(&str, &str)] = &[
    ("data.view", "the window state of the data sets is view state and no undo step; tests/it/data_link.rs holds it"),
    ("data.link", "needs a data set and shapes to link; tests/it/data_linking.rs holds its one undo step"),
    ("data.unlink", "needs a data set and shapes to link; tests/it/data_linking.rs holds its one undo step"),
    ("data.autolink", "needs a data set and shapes to link; tests/it/data_linking.rs holds its one undo step"),
    ("data.create_shapes", "needs a data set and shapes to link; tests/it/data_linking.rs holds its one undo step"),
    ("data.refresh", "needs a data set of a file on the disk; tests/it/data_refresh.rs holds its one undo step"),
    ("data.resolve", "needs a shape in conflict after a refresh of a file; tests/it/data_refresh.rs holds its one undo step"),
    (
        "edit.paste_external",
        "puts on a page what a window read from another program, which no command can give the session (Session::receive_clipboard); tests/it/external_command.rs holds its one undo step",
    ),
    (
        "file.new",
        "replaces the session's document and starts a fresh history; M0 has no save, so there is no saved state for undo to protect (revisit with file save)",
    ),
    (
        "file.open",
        "replaces the session's document and starts a fresh history, as file.new does; M2 has no save, so there is no saved state for undo to protect, and a file that cannot be opened leaves the open document as it is (revisit with file save)",
    ),
    (
        "file.save",
        "writes the file and marks the drawing saved; the document is not changed, so there is nothing to take back (undo after a save makes the drawing unsaved again)",
    ),
    ("file.save_as", "as file.save, to a path the caller gives: the document is not changed"),
    ("file.export", "writes a picture of one page to a path the caller gives; the document is not changed and no file of the drawing is written"),
    (
        "report.export",
        "writes the rows of a shape report to a CSV file at a path the caller gives; the document is not changed and no file of the drawing is written",
    ),
    (
        "file.print",
        "writes the sheets a print would take to a PDF at a path the caller gives; the document is not changed and no file of the drawing is written",
    ),
    (
        "stencil.open",
        "adds a stencil file to the session's open stencils, which are not part of the document or its history; a failed batch or command puts them back",
    ),
    (
        "stencil.close",
        "takes a stencil out of the session's open stencils: not part of the document or its history, and a drawing that took masters from it keeps them",
    ),
    (
        "stencil.copy",
        "puts what a drop of each master would make on the session's clipboard; the document is not changed, so there is nothing to take back",
    ),
    (
        "text.update_fields",
        "works the text of the fields out again, and a call that finds every field showing what its row gives (the sweep's drawing has none) changes nothing and is no step; a call that changes a text is one undo step (tests/it/fields.rs)",
    ),
    ("edit.undo", "moves back along the history; the step it takes back is put again by edit.redo"),
    ("edit.redo", "moves forward along the history; the step it puts again is taken back by edit.undo"),
    ("edit.copy", "puts copies of shapes aside on the session's clipboard; the document is not changed, so there is nothing to take back"),
    (
        "edit.copy_drawio",
        "answers the shapes as a diagram's text for the system clipboard; the document and the session's copy are not changed, so there is nothing to take back",
    ),
    (
        "window.settings.set",
        "changes the drawing's window settings (grid, rulers, guides, connection points) and marks it unsaved, but is no undo step by the owner's ruling: undo and redo leave the settings alone",
    ),
    (
        "comment.markers",
        "turns the markers of the comments on or off (Show Markup) and marks the drawing unsaved, but is no undo step by the owner's ruling for the View settings: undo and redo leave the setting alone",
    ),
    (
        "autoconnect.set",
        "changes the drawing's AutoConnect box and marks it unsaved, but is no undo step, which extends the owner's ruling for the View settings: undo and redo leave the box alone",
    ),
    (
        "page_breaks.set",
        "changes the drawing's Page Breaks box (View, Show) and marks it unsaved, but is no undo step, which extends the owner's ruling for the View settings: undo and redo leave the box alone",
    ),
    (
        "stencil.add_quick",
        "changes the Quick Shapes of a stencil in the drawing's own data and marks it unsaved, but is no undo step (a setting, as the View boxes are): undo and redo leave the choice alone",
    ),
    (
        "stencil.remove_quick",
        "changes the Quick Shapes of a stencil in the drawing's own data and marks it unsaved, but is no undo step (a setting, as the View boxes are): undo and redo leave the choice alone",
    ),
    (
        "stencil.reset",
        "gives a stencil its own Quick Shapes back in the drawing's own data and marks it unsaved, but is no undo step (a setting, as the View boxes are): undo and redo leave the choice alone",
    ),
    (
        "snap.set",
        "changes the drawing's Snap and Glue options, Dynamic Grid and snap strengths and marks it unsaved, but is no undo step, which extends the owner's ruling for the View settings: undo and redo leave them alone",
    ),
];

/// A picture file for the sweep of `insert.picture`: a PNG of 8 by 8 pixels, written once to a name of this process's own.
fn sweep_picture() -> String {
    let path = std::env::temp_dir().join(format!("diacraft-engine-sweep-{}.png", std::process::id()));
    std::fs::write(&path, crate::pictures::real_png(8, 8)).unwrap();
    path.to_str().unwrap().to_owned()
}

/// An SVG file for the sweep of `shape.convert_to_group`, written once to a name of this process's own.
fn sweep_svg() -> String {
    let path = std::env::temp_dir().join(format!("diacraft-engine-sweep-{}.svg", std::process::id()));
    std::fs::write(&path, diacraft_testkit::picture::SVG_SHAPES).unwrap();
    path.to_str().unwrap().to_owned()
}

/// Commands that change the document through history, each with params that must succeed and change
/// something.
pub(crate) fn undoable_samples() -> Vec<(&'static str, Value)> {
    vec![
        ("page.add", json!({})),
        ("page.add", json!({"name": "Extra"})),
        ("page.rename", json!({"id": 1, "name": "Renamed"})),
        ("page.add", json!({"name": "Copy", "like": 1})),
        ("page.add", json!({"background": true})),
        ("page.duplicate", json!({"id": 2})),
        ("page.type", json!({"type": "background", "page": 2})),
        ("page.background", json!({"background": 3, "page": 1})),
        ("page.design_background", json!({"design": "brackish-lintel"})),
        ("page.design_background_color", json!({"color": "#336699"})),
        ("page.design_border", json!({"design": "harbor-docket"})),
        ("page.design_title", json!({"text": "Sample"})),
        ("document.sketch", json!({"on": true})),
        ("data_graphic.apply", json!({"design": "reef-beads", "ids": [1]})),
        // A data set imported, then changed (`setup_for` imports it first).
        ("data.import", data_file()),
        ("data.set", json!({"set": 1, "rename": "Costs"})),
        ("data.columns", json!({"set": 1, "column": "Name", "visible": false})),
        ("data.configure_refresh", json!({"set": 1, "interval": 5})),
        // A block of two plants from shape 1, which is made a plant with a spacing (`setup_for`).
        ("garden.repeat", json!({"id": 1, "rows": 1, "columns": 2})),
        // A run that places its table on the page: shape 1 is of the instrument class (`report_setup`).
        ("report.run", json!({"report": "instrument-list", "place": true})),
        // The Inventory's table: it counts every shape of the page, shape 1 among them.
        ("report.run", json!({"report": "inventory", "place": true})),
        ("data_graphic.remove", json!({"ids": [1]})),
        ("data_graphic.after_link", json!({"on": false})),
        ("data_graphic.legend", json!({"direction": "horizontal"})),
        ("data_graphic.define", json!({"name": "Sweep", "items": [{"type": "text", "field": "{Status}"}]})),
        ("data_graphic.edit", json!({"name": "Sweep", "hides_text": true})),
        ("data_graphic.item", json!({"name": "Sweep", "item": {"type": "data_bar", "field": "{Progress}"}})),
        ("data_graphic.item_move", json!({"name": "Sweep", "index": 2, "to": 1})),
        ("data_graphic.item_delete", json!({"name": "Sweep", "index": 1})),
        ("data_graphic.rename", json!({"name": "Sweep", "to": "Renamed"})),
        ("data_graphic.duplicate", json!({"name": "Sweep"})),
        ("data_graphic.delete", json!({"name": "Sweep"})),
        ("data_graphic.field", json!({"field": "Progress", "on": true, "ids": [1]})),
        ("data_graphic.position", json!({"field": "Progress", "horizontal": "far_left", "ids": [1]})),
        ("file.set_print_header_footer", json!({"header_left": "Sweep &p"})),
        ("page.size", json!({"preset": "a4"})),
        ("page.orientation", json!({"orientation": "portrait"})),
        ("page.scale", json!({"preset": "arch_1_4"})),
        ("page.units", json!({"units": "MM"})),
        ("page.paper", json!({"kind": 5})),
        ("page.auto_size", json!({"on": true})),
        ("page.fit_to_drawing", json!({})),
        (
            "page.set_routing",
            json!({"style": "flowchart", "direction": "left_to_right", "separate": "all", "connector_to_shape": {"x": 0.3, "y": 0.35}}),
        ),
        (
            "page.ruler_grid",
            json!({"grid_x": "fixed", "min_spacing_x": 0.5, "subdivisions_y": "coarse", "ruler_zero_x": 1.5, "grid_origin_y": -0.25}),
        ),
        ("page.delete", json!({"id": 2})),
        ("page.move", json!({"id": 2, "to": 0})),
        (
            "command.batch",
            json!({"commands": [
                {"command": "page.add", "params": {"name": "Third"}},
                {"command": "page.add"},
                {"command": "page.rename", "params": {"id": 1, "name": "First"}},
                {"command": "document.inspect"},
            ], "label": "Three edits"}),
        ),
        ("shape.drop", json!({"master": "hexagon", "page": 1, "x": 4, "y": 4})),
        ("shape.move", json!({"ids": [1], "dx": 1, "dy": 1})),
        ("shape.resize", json!({"id": 1, "x": 1, "y": 1, "width": 3, "height": 2})),
        ("shape.delete", json!({"ids": [2]})),
        ("shape.set_screen_tip", json!({"id": 1, "text": "A small tip"})),
        ("shape.set_text", json!({"id": 1, "text": "Hello"})),
        ("edit.replace", json!({"what": "Hello", "with": "Jello", "scope": "all"})),
        ("connector.add", json!({"from": {"id": 1}, "to": {"id": 2}})),
        ("connector.reconnect", json!({"id": 3, "end": "end", "target": {"x": 9, "y": 1}})),
        ("connector.reverse_ends", json!({"ids": [3]})),
        ("connector.autoconnect", json!({"from": 1, "direction": "right"})),
        ("connector.autoconnect", json!({"from": 2, "direction": "down", "master": "hexagon"})),
        ("connector.style", json!({"style": "curved", "ids": [3]})),
        ("connector.edit_path", json!({"id": 3, "leg": 1, "to": 3.5})),
        ("connector.reroute", json!({"ids": [3], "mode": "never"})),
        ("connector.reset", json!({"ids": [3]})),
        ("connector.line_jumps", json!({"code": 2})),
        ("layer.add", json!({"name": "Sweep"})),
        ("layer.set", json!({"layer": 0, "visible": false})),
        ("layer.assign", json!({"ids": [1], "layers": [0]})),
        ("layer.delete", json!({"layer": 0})),
        ("container.add", json!({"x": 4, "y": 4})),
        ("container.style", json!({"ids": [1], "style": "tint"})),
        ("container.heading", json!({"ids": [1], "rotate": true})),
        ("container.margin", json!({"ids": [1], "margin": "wide"})),
        ("container.fit", json!({"ids": [1]})),
        ("container.auto_resize", json!({"ids": [1], "mode": "fit"})),
        ("container.lock", json!({"ids": [1]})),
        ("container.disband", json!({"ids": [1]})),
        ("container.add_member", json!({"ids": [1]})),
        ("list.insert", json!({"list": 1, "ids": [9]})),
        ("list.reorder", json!({"list": 1, "ids": [10], "at": 1})),
        ("container.attach_edge", json!({"id": 2, "container": 1, "edge": "left"})),
        ("swimlane.create", json!({"x": 1, "y": 8, "lanes": 2, "phases": 2})),
        ("swimlane.insert", json!({"lane": 3})),
        ("swimlane.insert_phase", json!({"phase": 6})),
        ("swimlane.move", json!({"lane": 4, "to": 0})),
        ("swimlane.resize", json!({"id": 3, "size": 2.0})),
        ("swimlane.orientation", json!({"orientation": "vertical"})),
        ("swimlane.direction", json!({"direction": "right_to_left"})),
        ("swimlane.rotate_label", json!({"ids": [3]})),
        ("swimlane.style", json!({"style": "fill-1"})),
        ("insert.picture", json!({"path": sweep_picture()})),
        ("hyperlink.set", json!({"id": 1, "links": [{"address": "https://sweep.example/", "description": "Sweep"}]})),
        ("hyperlink.add", json!({"ids": [1, 2], "links": [{"address": "https://sweep.example/add", "description": "Sweep"}]})),
        ("comment.add", json!({"text": "Sweep"})),
        ("comment.reply", json!({"comment": 1, "text": "Sweep reply"})),
        ("comment.edit", json!({"comment": 1, "text": "Sweep, edited"})),
        ("comment.delete", json!({"comment": 1})),
        ("shapedata.define", json!({"id": 1, "fields": [{"label": "Sweep", "type": "number", "value": "3"}]})),
        ("shapedata.set", json!({"id": 1, "row": "Setup", "value": "4"})),
        // Shape data sets: all but the first are given the set `Sweep` (`setup_for`).
        ("shapedata.set_add", json!({"name": "Sweep"})),
        ("shapedata.set_rename", json!({"name": "Sweep", "to": "Swept"})),
        ("shapedata.set_define", json!({"name": "Sweep", "fields": [{"label": "Cost", "type": "number", "value": "3"}]})),
        ("shapedata.set_delete", json!({"name": "Sweep"})),
        ("shapedata.set_apply", json!({"sets": ["Sweep"], "ids": [1]})),
        ("shape.alt_text", json!({"id": 1, "title": "Sweep", "description": "A sweep shape"})),
        // Diagram validation: the ones that act on an issue are given the one a loose connector raises (`setup_for`).
        ("process.check_diagram", json!({})),
        ("process.import_rules", json!({"from": "flowchart"})),
        ("process.rule_set_enable", json!({"rule_set": 1, "enabled": false})),
        ("process.show_ignored", json!({"on": true})),
        ("process.ignore_issue", json!({"issue": 1})),
        ("process.stop_ignoring_issue", json!({"issue": 1})),
        ("process.ignore_rule", json!({"issue": 1})),
        ("process.stop_ignoring_rule", json!({"issue": 1})),
        ("page.alt_text", json!({"title": "Sweep"})),
        ("master.alt_text", json!({"id": 1, "title": "Sweep"})),
        ("sheet.set_cell", json!({"id": 1, "cell": "Width", "formula": "3"})),
        ("sheet.set_cells", json!({"writes": [{"id": 1, "cell": "Width", "formula": "2.5"}, {"page": 1, "cell": "PageHeight", "formula": "9"}]})),
        ("sheet.add_row", json!({"id": 1, "section": "Scratch"})),
        ("sheet.delete_row", json!({"id": 1, "section": "Scratch", "row": 1})),
        ("sheet.add_section", json!({"id": 1, "section": "Prop"})),
        ("sheet.delete_section", json!({"id": 1, "section": "Scratch"})),
        ("shape.run_action", json!({"id": 1, "row": "Flip"})),
        ("shape.restore_default_size", json!({"id": 1})),
        ("shape.move_control", json!({"id": 1, "row": 0, "dx": 0.25, "dy": 0.1})),
        ("callout.insert", json!({"ids": [1], "style": "speech_box"})),
        ("callout.attach", json!({"id": 3, "target": 1})),
        ("callout.detach", json!({"id": 3, "x": 7, "y": 7})),
        ("callout.fields", json!({"id": 2, "separator": " - "})),
        ("text.insert_field", json!({"id": 1, "category": "page", "field": "page_number"})),
        ("text.insert", json!({"id": 1, "text": "x"})),
        ("shape.rotate", json!({"ids": [1], "by": 30})),
        ("shape.flip", json!({"ids": [1, 2], "axis": "horizontal"})),
        ("shape.order", json!({"ids": [1], "to": "front"})),
        ("shape.align", json!({"ids": [1, 2], "how": "left"})),
        ("shape.format", json!({"ids": [1, 3], "fill": "#336699", "line": "#CC0000", "weight": 1.5, "end_arrow": 13})),
        (
            "shape.gradient",
            json!({"ids": [1, 3], "angle": 45, "stops": [{"position": 0, "color": "#336699"}, {"position": 1, "color": "#CC0000", "transparency": 20}]}),
        ),
        ("shape.shadow", json!({"ids": [1, 3], "preset": "bottom_right"})),
        ("shape.sketch", json!({"ids": [1, 3], "on": true})),
        ("shape.reflection", json!({"ids": [1, 3], "size": 40, "distance": 3})),
        ("shape.glow", json!({"ids": [1, 3], "size": 8, "colour": "#336699"})),
        ("shape.soft_edges", json!({"ids": [1], "size": 4})),
        ("shape.bevel", json!({"ids": [3], "top": "round", "top_width": 6, "top_height": 6})),
        ("shape.rotation_3d", json!({"ids": [1], "x": 20, "perspective": 30})),
        ("shape.quick_style", json!({"ids": [1, 2], "row": 2, "column": 3})),
        ("text.format", json!({"ids": [1], "bold": true, "size": 11, "color": "#202020", "align": "left"})),
        ("document.next_format", json!({"bold": true, "fill": "#FF0000", "size": 18})),
        ("document.set_properties", json!({"title":"Sweep document metadata","author":"Sweep"})),
        ("edit.cut", json!({"ids": [2]})),
        ("edit.paste", json!({})),
        ("edit.paste_hyperlink", json!({"address": "https://sweep.example/a"})),
        ("shape.duplicate", json!({"ids": [1, 2, 3]})),
        ("shape.transfer_page", json!({"ids": [1, 2, 3], "page": 1, "to": 2})),
        ("shape.group", json!({"ids": [1, 2]})),
        ("shape.ungroup", json!({"ids": [4]})),
        ("shape.convert_to_group", json!({"ids": [4]})),
        ("shape.add_to_group", json!({"group": 4, "ids": [3]})),
        ("shape.remove_from_group", json!({"ids": [1]})),
        ("shape.change", json!({"ids": [1], "master": "ellipse"})),
        ("shape.union", json!({"ids": [1, 2]})),
        ("shape.combine", json!({"ids": [1, 2]})),
        ("shape.fragment", json!({"ids": [1, 2]})),
        ("shape.intersect", json!({"ids": [1, 2]})),
        ("shape.subtract", json!({"ids": [1, 2]})),
        ("shape.join", json!({"ids": [1, 2]})),
        ("shape.trim", json!({"ids": [1, 2]})),
        ("shape.offset", json!({"ids": [1, 2], "distance": 0.25})),
        ("shape.fit_curve", json!({"ids": [1, 2], "tolerance": 0.5})),
        ("text.box", json!({"page": 1, "x": 4, "y": 4, "text": "Hi"})),
        ("shape.draw", json!({"page": 1, "tool": "pencil", "points": [[8, 1], [9, 1.5], [9.5, 3]]})),
        ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[8, 5], [10, 6]], "shift": true})),
        ("shape.draw", json!({"page": 1, "tool": "line", "points": [[6, 9], [8, 9]], "continue": 4})),
        ("shape.close", json!({"id": 4})),
        ("shape.vertex_move", json!({"id": 4, "section": 0, "row": 2, "x": 5.5, "y": 6.5})),
        ("shape.vertex_add", json!({"id": 4, "x": 3, "y": 7.5})),
        ("shape.vertex_delete", json!({"id": 4, "section": 0, "row": 3})),
        ("shape.segment_bend", json!({"id": 4, "section": 0, "row": 2, "x": 3, "y": 9})),
        ("shape.arc_eccentricity", json!({"id": 4, "section": 0, "row": 2, "angle": 20, "ratio": 2})),
        ("text.block_move", json!({"id": 1, "dx": 0.5, "dy": 0.25})),
        ("text.block_resize", json!({"id": 1, "x": 1, "y": 1, "width": 2, "height": 1})),
        ("text.block_rotate", json!({"id": 1, "by": 30})),
        ("theme.apply", json!({"theme": "tidepool", "variant": 1, "scope": "all"})),
        ("theme.variant", json!({"colors": 2})),
        ("theme.color_set", json!({"set": "brine_ledger", "scope": "all"})),
        ("theme.effects", json!({"scheme": "cinderglow"})),
        ("theme.connectors", json!({"scheme": "inkstone"})),
        ("theme.embellishment", json!({"level": "high"})),
        ("theme.colors_new", json!({"name": "Harbour", "colors": sweep_colours()})),
        ("theme.colors_edit", json!({"name": "Harbour", "colors": {"accent1": "#AABBCC"}})),
        ("theme.colors_duplicate", json!({"name": "Harbour"})),
        ("theme.colors_delete", json!({"name": "Harbour"})),
        ("shape.place", json!({"ids": [1, 2], "x": 6.5})),
        ("shape.pin", json!({"ids": [1, 2], "at": "top-left"})),
        ("shape.size", json!({"ids": [1, 2], "width": 3, "height": 2})),
        ("shape.set_end", json!({"id": 3, "end": "end", "x": 9, "y": 3})),
        ("shape.set_length", json!({"id": 3, "length": 2.5})),
        ("shape.set_behavior", json!({"ids": [1], "placement": "none", "route_through_x": true})),
        ("shape.protect", json!({"ids": [1, 2], "locks": {"width": true, "move_x": true, "LockDelete": true}})),
        ("shape.allow_themes", json!({"ids": [1, 2], "allow": false})),
        ("shape.remove_theme", json!({"ids": [1, 2]})),
        ("page.relayout", json!({"style": "flowchart", "direction": "top_to_bottom", "spacing": 0.9})),
        ("orgchart.import", {
            let path = std::env::temp_dir().join(format!("diacraft-engine-employees-{}.csv", std::process::id()));
            std::fs::write(&path, "ID,Manager,Name\n1,,Mina\n2,1,Lou").unwrap();
            json!({"path":path,"mapping":{"identifier":0,"reports_to":1,"name":2}})
        }),
        ("orgchart.layout", json!({"layout": "left_to_right"})),
        ("orgchart.relayout", json!({})),
        ("orgchart.arrange", json!({"id": 1, "arrangement": "vertical_right"})),
        ("orgchart.link", json!({"id": 10, "manager": 5})),
        ("orgchart.picture_set", json!({"id": 5, "path": sweep_picture()})),
        ("orgchart.picture_delete", json!({"id": 5})),
        ("orgchart.picture_hide", json!({"id": 5})),
        ("orgchart.change_style", json!({"style": "tide-ledger"})),
        // The one-step form: with `layout` (the default) the change is two steps, "Apply Style" then "Layout", which `org_families.rs` checks.
        ("orgchart.change_family", json!({"family": "compact", "layout": false})),
        ("shape.autospace", json!({"horizontal": 7.5, "vertical": 7.5})),
        ("shape.rotate_diagram", json!({"how": "rotate_right"})),
        ("page.spacing", json!({"horizontal": 0.8, "vertical": 0.6})),
        ("page.avoid_page_breaks", json!({"on": true})),
        ("shape.move_off_page_breaks", json!({})),
        ("guide.add", json!({"page": 1, "orientation": "vertical", "at": 3})),
        ("guide.move", json!({"id": 1, "at": 4})),
        ("guide.delete", json!({"id": 1})),
        ("connector.autoconnect", json!({"from": 1, "direction": "up", "existing": true})),
        ("connector.autoconnect", json!({"from": 1, "direction": "up", "to": 2, "to_point": 1})),
        // Both shapes get points in the middle of their portions, and the connector glued to them stays glued.
        ("shape.connection_points", json!({"ids": [1, 2], "action": "double"})),
        // A month calendar, a Gantt chart and a timeline built again (shape 1, `setup_for`).
        ("calendar.configure", json!({"id": 1, "month": 2, "year": 2028, "first_weekday": "sunday"})),
        ("gantt.chart", json!({"id": 1, "tasks": 3, "start": "2028-02-01", "finish": "2028-02-15"})),
        ("gantt.task", json!({"action": "new", "ids": [1]})),
        ("timeline.configure", json!({"id": 1, "start": "2027-01-01", "finish": "2027-07-01", "scale": "months"})),
    ]
}

/// An org chart: an Executive (shape 1), a Manager dropped on it and so linked (shape 5, connector 9), another Manager apart (shape 10), and the first pulled out of line so that a layout
/// has something to move; the picture commands that take a picture away or hide it start from one on shape 5. Each position is a group of the band, the name member the band holds and
/// the frame, which take the three `ID`s after its own.
fn org_chart_setup(id: &str) -> Vec<(&'static str, Value)> {
    let mut setup = vec![
        ("shape.drop", json!({"master": "orgchart.executive", "page": 1, "x": 4, "y": 8})),
        ("shape.drop", json!({"master": "orgchart.manager", "page": 1, "x": 4, "y": 8})),
        ("shape.drop", json!({"master": "orgchart.manager", "page": 1, "x": 9, "y": 3})),
        ("shape.move", json!({"ids": [5], "dx": 3.0, "dy": -2.0})),
    ];
    if matches!(id, "orgchart.picture_delete" | "orgchart.picture_hide") {
        setup.push(("orgchart.picture_set", json!({"id": 5, "path": sweep_picture()})));
    }
    setup
}

/// The commands that must have run before a sample: the editing commands need shapes. Two shapes (1 and 2) and a connector between them (3).
/// What the ShapeSheet's commands start from (and 5): a cell to write, a section to add: the shape alone (shape 1); a row to add or delete, a section to delete: the
/// shape with a Scratch section of one row. A data graphic's commands start from theirs ([`data_graphic_setup`]); `None` for any other command.
fn sheet_setup(id: &str) -> Option<Vec<(&'static str, Value)>> {
    let shape = ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2, "y": 2}));
    match id {
        // Alt text to set: a shape (shape 1), and with it the master it is dropped from (master 1).
        "sheet.set_cell" | "sheet.set_cells" | "sheet.add_section" | "shape.alt_text" | "master.alt_text" => Some(vec![shape]),
        "sheet.add_row" | "sheet.delete_row" | "sheet.delete_section" => {
            Some(vec![shape, ("sheet.add_section", json!({"id": 1, "section": "Scratch"}))])
        }
        _ => data_graphic_setup(id),
    }
}

/// A data graphic to give or to take off: a shape (shape 1), with a graphic for the removal. `None` for any other command.
fn data_graphic_setup(id: &str) -> Option<Vec<(&'static str, Value)>> {
    let shape = ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 4, "y": 4}));
    match id {
        "data_graphic.apply" => Some(vec![shape]),
        // A page that shows a data graphic: shape 1 with a Progress field and a data graphic of a bar on it.
        "data_graphic.legend" => Some(vec![
            shape,
            progress_field(),
            ("data_graphic.define", json!({"name": "Sweep", "items": [{"type": "data_bar", "field": "{Progress}"}]})),
            ("data_graphic.apply", json!({"graphic": "Sweep", "ids": [1]})),
        ]),
        "data_graphic.remove" => Some(vec![shape, ("data_graphic.apply", json!({"design": "reef-beads", "ids": [1]}))]),
        // A definition to change: two items, so that one can move and one can go.
        "data_graphic.edit"
        | "data_graphic.item"
        | "data_graphic.item_move"
        | "data_graphic.item_delete"
        | "data_graphic.rename"
        | "data_graphic.duplicate"
        | "data_graphic.delete" => Some(vec![(
            "data_graphic.define",
            json!({"name": "Sweep", "items": [{"type": "text", "field": "{Status}"}, {"type": "data_bar", "field": "{Progress}"}]}),
        )]),
        // A field to show on shape 1, and one it shows, to move.
        "data_graphic.field" => Some(vec![shape, progress_field()]),
        "data_graphic.position" => Some(vec![shape, progress_field(), ("data_graphic.field", json!({"field": "Progress", "on": true, "ids": [1]}))]),
        // A report to run: shape 1 given the instrument class.
        "report.run" => Some(vec![
            shape,
            ("sheet.add_section", json!({"id": 1, "section": "User"})),
            ("sheet.add_row", json!({"id": 1, "section": "User", "name": "ShapeClass"})),
            ("sheet.set_cell", json!({"id": 1, "cell": "User.ShapeClass", "formula": "\"Instrument\""})),
        ]),
        _ => None,
    }
}

/// Shape 1 given a number field called Progress.
fn progress_field() -> (&'static str, Value) {
    ("shapedata.define", json!({"id": 1, "fields": [{"label": "Progress", "name": "Progress", "type": "number", "value": "40"}]}))
}

/// The nine colours of a custom set of theme colours.
fn sweep_colours() -> Value {
    json!({"accent1": "#112233", "accent2": "#223344", "accent3": "#334455", "accent4": "#445566", "accent5": "#556677", "accent6": "#667788",
        "dark": "#000011", "light": "#FFFFEE", "background": "#F0F0F0"})
}

/// The setup of a command that works on a page's design or on the list of pages.
fn design_setup(id: &str) -> Option<Vec<(&'static str, Value)>> {
    match id {
        // A variant is a variant of a theme the page has, and effects and connectors go to a page that has one.
        "theme.variant" | "theme.effects" | "theme.connectors" | "theme.embellishment" | "theme.colors_new" => {
            Some(vec![("theme.apply", json!({"theme": "tidepool"}))])
        }
        // A custom set to change or copy; to delete one, no page takes it.
        "theme.colors_edit" | "theme.colors_duplicate" | "theme.colors_delete" => {
            let mut setup =
                vec![("theme.apply", json!({"theme": "tidepool"})), ("theme.colors_new", json!({"name": "Harbour", "colors": sweep_colours()}))];
            if id == "theme.colors_delete" {
                setup.push(("theme.apply", json!({"theme": "tidepool"})));
            }
            Some(setup)
        }
        // A title to change: the page has a border design.
        "page.design_title" => Some(vec![("page.design_border", json!({"design": "harbor-docket"}))]),
        // A ground to colour: the page has a background design.
        "page.design_background_color" => Some(vec![("page.design_background", json!({"design": "brackish-lintel"}))]),
        // A page is given a background page: the drawing has one (the third page).
        "page.background" => Some(vec![("page.add", json!({"background": true}))]),
        _ => None,
    }
}

/// What a container's, a swimlane's and a callout's commands start from. `None` for any other command.
fn structure_setup(id: &str) -> Option<Vec<(&'static str, Value)>> {
    // A container to work on (the shape 1, empty, in the middle of the page); `container.fit` and `container.attach_edge` need a member of it (the shape 2); `container.add_member`
    // needs a shape lying over a container that holds nothing (the shapes 1 and 2).
    if id == "container.add_member" {
        return Some(vec![("shape.drop", json!({"master": "rectangle", "page": 1, "x": 4, "y": 4})), ("container.add", json!({"x": 4, "y": 4}))]);
    }
    if matches!(id, "container.fit" | "container.attach_edge") {
        let mut setup = vec![("container.add", json!({"x": 4, "y": 4})), ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 4, "y": 4}))];
        if id == "container.fit" {
            setup.push(("container.auto_resize", json!({"ids": [1], "mode": "none"})));
            setup.push(("shape.move", json!({"ids": [2], "dx": 0.6, "dy": 0.0})));
        }
        return Some(setup);
    }
    // A classifier list: the shape 1, a UML Class (its parts are 2 to 5 and its three items 6 to 8), and two Members (9 and 10) away from it; `list.reorder` runs on the two
    // already put in it.
    if matches!(id, "list.info" | "list.insert" | "list.reorder") {
        let mut setup = vec![
            ("shape.drop", json!({"master": "uml-class.class", "page": 1, "x": 3, "y": 6})),
            ("shape.drop", json!({"master": "uml-class.member", "page": 1, "x": 7, "y": 3})),
            ("shape.drop", json!({"master": "uml-class.member", "page": 1, "x": 7, "y": 2})),
        ];
        if id == "list.reorder" {
            setup.push(("list.insert", json!({"list": 1, "ids": [9, 10]})));
        }
        return Some(setup);
    }
    // A structure of two lanes and two phases to work on: the frame is the shape 1, its list of lanes 2, the lanes 3 and 4, the list of phases 5 and the phases 6 and 7.
    if id.starts_with("swimlane.") && id != "swimlane.create" && id != "swimlane.info" {
        return Some(vec![("swimlane.create", json!({"x": 1, "y": 8, "lanes": 2, "phases": 2}))]);
    }
    if matches!(id, "container.style" | "container.heading" | "container.margin" | "container.auto_resize" | "container.lock" | "container.disband") {
        return Some(vec![("container.add", json!({"x": 4, "y": 4}))]);
    }
    // A callout to tie and untie: the two shapes and a callout tied to nothing (shape 3).
    if matches!(id, "callout.attach" | "callout.detach") {
        return Some(vec![
            ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2, "y": 2})),
            ("shape.drop", json!({"master": "ellipse", "page": 1, "x": 6, "y": 4})),
            ("callout.insert", json!({"x": 5, "y": 7})),
        ]);
    }
    None
}

/// `shape.restore_default_size` runs on a shape whose built-in master declares a default size, and no shipped master does yet: the sweep declares it for the pentagon while it runs its samples.
pub(crate) fn declared_default_size() -> testing::Declared {
    static ROWS: [RowBehaviour; 1] = [RowBehaviour { row: "SetDefaultSize", behaviour: Behaviour::RestoreDefaultSize, formula: None }];
    testing::declare("pentagon", &ROWS, None)
}

/// A data callout tied to a shape, for `callout.fields`: the rectangle (shape 1) and the callout (shape 2).
fn callout_fields_setup(id: &str) -> Option<Vec<(&'static str, Value)>> {
    (id == "callout.fields").then(|| {
        vec![
            ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2, "y": 2})),
            ("shape.drop", json!({"master": "callouts.custom-callout-1", "page": 1, "x": 6, "y": 6})),
            ("callout.attach", json!({"id": 2, "target": 1})),
        ]
    })
}

fn early_setup(id: &str) -> Option<Vec<(&'static str, Value)>> {
    if let Some(setup) = design_setup(id).or_else(|| callout_fields_setup(id)).or_else(|| data_set_setup(id)) {
        return Some(setup);
    }
    // A shape for the page to be fitted to.
    if id == "page.fit_to_drawing" {
        return Some(vec![("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2, "y": 2}))]);
    }
    // A guide to move or delete: the first shape of the page.
    if matches!(id, "guide.move" | "guide.delete") {
        return Some(vec![("guide.add", json!({"page": 1, "orientation": "horizontal", "at": 2}))]);
    }
    // A comment to answer, to edit or to take away: one on the page (comment 1).
    if matches!(id, "comment.reply" | "comment.edit" | "comment.delete") {
        return Some(vec![("comment.add", json!({"text": "Setup"}))]);
    }
    // A layer to change, to put a shape on or to remove, and for the assignment a shape (shape 1).
    if matches!(id, "layer.set" | "layer.assign" | "layer.delete") {
        let mut setup = vec![("layer.add", json!({"name": "Setup"}))];
        if id == "layer.assign" {
            setup.push(("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2, "y": 2})));
        }
        return Some(setup);
    }
    sheet_setup(id)
}

/// The params of an import that needs no file on the disk: the bytes of `ID,Name` and one row.
fn data_file() -> Value {
    json!({"kind": "csv", "bytes": "SUQsTmFtZQoxLEFubgo="})
}

/// A data set to read or change: one imported from bytes is data set 1.
fn data_set_setup(id: &str) -> Option<Vec<(&'static str, Value)>> {
    matches!(id, "data.rows" | "data.set" | "data.columns" | "data.configure_refresh" | "data.refresh_status" | "data.conflicts")
        .then(|| vec![("data.import", data_file())])
}

pub(crate) fn setup_for(id: &str) -> Vec<(&'static str, Value)> {
    if let Some(setup) = early_setup(id) {
        return setup;
    }
    // A rule set to switch: the DiaCraft Rule Set, imported, is rule set 1.
    if id == "process.rule_set_enable" {
        return vec![("process.import_rules", json!({"from": "diacraft"}))];
    }
    // An issue to act on: a connector with one end in the air, which the DiaCraft Rule Set's check finds (issue 1), ignored first where the command is a stop.
    if matches!(
        id,
        "process.ignore_issue" | "process.ignore_rule" | "process.stop_ignoring_issue" | "process.stop_ignoring_rule" | "process.issue_shapes"
    ) {
        let mut steps = vec![
            ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2, "y": 2})),
            ("connector.add", json!({"from": {"id": 1}, "to": {"x": 6, "y": 6}})),
            ("process.check_diagram", json!({})),
        ];
        match id {
            "process.stop_ignoring_issue" => steps.push(("process.ignore_issue", json!({"issue": 1}))),
            "process.stop_ignoring_rule" => steps.push(("process.ignore_rule", json!({"issue": 1}))),
            _ => {}
        }
        return steps;
    }
    // A menu item to choose: a shape (shape 1) with a row of its own that flips it.
    if id == "shape.run_action" {
        return vec![
            ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2, "y": 2})),
            ("sheet.add_section", json!({"id": 1, "section": "Actions"})),
            ("sheet.add_row", json!({"id": 1, "section": "Actions", "name": "Flip"})),
            ("sheet.set_cell", json!({"id": 1, "cell": "Actions.Flip.Menu", "formula": "\"Flip\""})),
            ("sheet.set_cell", json!({"id": 1, "cell": "Actions.Flip.Action", "formula": "DOCMD(1057)"})),
        ];
    }
    // A size to go back to: a shape (shape 1) of the master the sweep declares a default size for ([`declared_default_size`]), with default sizes it does not have.
    if id == "shape.restore_default_size" {
        return vec![
            ("shape.drop", json!({"master": "pentagon", "page": 1, "x": 2, "y": 2})),
            ("sheet.add_section", json!({"id": 1, "section": "User"})),
            ("sheet.add_row", json!({"id": 1, "section": "User", "name": "DefaultWidth"})),
            ("sheet.set_cell", json!({"id": 1, "cell": "User.DefaultWidth.Value", "formula": "3 in"})),
            ("sheet.add_row", json!({"id": 1, "section": "User", "name": "DefaultHeight"})),
            ("sheet.set_cell", json!({"id": 1, "cell": "User.DefaultHeight.Value", "formula": "2 in"})),
        ];
    }
    // A control handle to drag: a shape (shape 1) with a Controls section of one row, at its corner, free on both axes.
    if id == "shape.move_control" {
        return vec![
            ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2, "y": 2})),
            ("sheet.add_section", json!({"id": 1, "section": "Controls"})),
        ];
    }
    // A plant to repeat: shape 1 with the marker of a plant and a spacing.
    if id == "garden.repeat" {
        return vec![
            ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2, "y": 2})),
            ("sheet.add_section", json!({"id": 1, "section": "User"})),
            ("sheet.add_row", json!({"id": 1, "section": "User", "name": "DiaCraftPart"})),
            ("sheet.set_cell", json!({"id": 1, "cell": "User.DiaCraftPart", "formula": "\"plant\""})),
            ("shapedata.define", json!({"id": 1, "fields": [{"label": "Spacing", "name": "Spacing", "type": "number", "value": "1 in"}]})),
        ];
    }
    // A set to rename, define, delete or apply, and a shape (1) it can go to.
    if matches!(id, "shapedata.set_rename" | "shapedata.set_define" | "shapedata.set_delete" | "shapedata.set_apply") {
        return vec![("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2, "y": 2})), ("shapedata.set_add", json!({"name": "Sweep"}))];
    }
    // A value to enter: a shape with a field (shape 1).
    if id == "shapedata.set" {
        return vec![
            ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2, "y": 2})),
            ("shapedata.define", json!({"id": 1, "fields": [{"label": "Setup", "name": "Setup", "type": "number"}]})),
        ];
    }
    if let Some(setup) = structure_setup(id) {
        return setup;
    }
    // A page two sheets across with a shape that lies across the break between them (a sheet is 10.5 to 11 inches wide, so 10 to 11.5 is across either): the shape 1.
    if id == "shape.move_off_page_breaks" {
        return vec![
            ("page.size", json!({"width": 20, "height": 7.5})),
            ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 10.75, "y": 4})),
        ];
    }
    if id.starts_with("orgchart.") {
        return org_chart_setup(id);
    }
    // A shape of the Schedule stencils to build again: a month calendar, a Gantt Chart frame with its chart, a timeline (shape 1).
    match id {
        "calendar.configure" => return vec![("shape.drop", json!({"master": "calendar.month", "page": 1, "x": 5, "y": 4}))],
        "gantt.chart" | "gantt.task" => return vec![("shape.drop", json!({"master": "gantt.gantt-chart-frame", "page": 1, "x": 3, "y": 6}))],
        "timeline.configure" => return vec![("shape.drop", json!({"master": "timeline.block-timeline", "page": 1, "x": 5, "y": 4}))],
        _ => {}
    }
    if !(id.starts_with("shape.")
        || id == "page.relayout"
        || id.starts_with("callout.")
        || id.starts_with("connector.")
        || id.starts_with("hyperlink.")
        || id.starts_with("shapedata.")
        || id.starts_with("text.")
        || matches!(id, "edit.cut" | "edit.paste" | "edit.replace"))
    {
        return Vec::new();
    }
    // The shape operations need shapes that overlap: a second rectangle across the first (the others have an ellipse far from it).
    let overlapping = matches!(
        id,
        "shape.union"
            | "shape.combine"
            | "shape.fragment"
            | "shape.intersect"
            | "shape.subtract"
            | "shape.join"
            | "shape.trim"
            | "shape.offset"
            | "shape.fit_curve"
    );
    let second = if overlapping {
        json!({"master": "rectangle", "page": 1, "x": 2.5, "y": 2.3})
    } else {
        json!({"master": "ellipse", "page": 1, "x": 6, "y": 4})
    };
    let mut setup = vec![("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2, "y": 2})), ("shape.drop", second)];
    if id == "shape.transfer_page" {
        setup.push(("page.add", json!({"name":"Destination"})));
    }
    if id != "connector.add" {
        setup.push(("connector.add", json!({"from": {"id": 1}, "to": {"id": 2}})));
    }
    // Something to paste: shapes 1 and 2 and the connector between them, on the clipboard. Something to ungroup: group 4 of shapes 1 and 2.
    if id == "edit.paste" {
        setup.push(("edit.copy", json!({"ids": [1, 2, 3]})));
    }
    if matches!(id, "shape.ungroup" | "shape.add_to_group" | "shape.remove_from_group") {
        setup.push(("shape.group", json!({"ids": [1, 2]})));
    }
    // Something to convert: an SVG picture (shape 4).
    if id == "shape.convert_to_group" {
        setup.push(("insert.picture", json!({"path": sweep_svg()})));
    }
    // A path to go on from and to close: a line (shape 4, after the two shapes and the connector).
    if matches!(
        id,
        "shape.close"
            | "shape.draw"
            | "shape.vertex_move"
            | "shape.vertex_add"
            | "shape.vertex_delete"
            | "shape.segment_bend"
            | "shape.arc_eccentricity"
            | "shape.vertices"
    ) {
        setup.push(("shape.draw", json!({"page": 1, "tool": "line", "points": [[1, 8], [5, 7]]})));
        setup.push(("shape.draw", json!({"page": 1, "tool": "line", "points": [[5, 7], [6, 9]], "continue": 4})));
    }
    // Edit Points: an elliptical arc to set the eccentricity of (row 2 of shape 4, bent from its line).
    if id == "shape.arc_eccentricity" {
        setup.push(("shape.segment_bend", json!({"id": 4, "section": 0, "row": 2, "x": 3, "y": 9})));
    }
    // Something to type into: a connector with its end free (the one between them has both ends glued).
    if matches!(id, "shape.set_end" | "shape.set_length") {
        setup.push(("connector.reconnect", json!({"id": 3, "end": "end", "target": {"x": 9, "y": 1}})));
    }
    // A Quick Style is taken from the page's theme: the page has one.
    // So is the theme that Remove Theme takes off the shapes.
    if matches!(id, "shape.quick_style" | "shape.remove_theme") {
        setup.insert(0, ("theme.apply", json!({"theme": "tidepool"})));
    }
    // Something to replace: a word in the text of shape 1.
    if id == "edit.replace" {
        setup.push(("shape.set_text", json!({"id": 1, "text": "Hello"})));
    }
    // Something to reset: a path moved by hand.
    if id == "connector.reset" {
        setup.push(("connector.edit_path", json!({"id": 3, "leg": 1, "to": 3.5})));
    }
    setup
}

fn rich_session() -> Session {
    let mut s = session_with_history();
    run(&mut s, "edit.undo", json!({}));
    s
}

fn is_internal(e: &EngineError) -> bool {
    matches!(e, EngineError::Internal { .. })
}

#[test]
fn every_command_has_unique_id_and_doc() {
    let specs = command_specs();
    let mut seen = HashSet::new();
    for c in specs {
        assert!(seen.insert(c.id), "duplicate command id `{}`", c.id);
        assert!(!c.label.trim().is_empty(), "`{}` has no label", c.id);
        let segments: Vec<&str> = c.id.split('.').collect();
        assert!(
            // A word may hold `_` after its first letter: M3's plan names `shape.set_text`.
            segments.len() >= 2
                && segments
                    .iter()
                    .all(|s| s.chars().next().is_some_and(|c| c.is_ascii_lowercase()) && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')),
            "`{}`: ids are dotted, namespaced words",
            c.id
        );
        assert!(c.menu.iter().all(|m| !m.trim().is_empty()), "`{}` has an empty menu name", c.id);
        assert!(c.shortcut.is_none_or(|s| !s.trim().is_empty()), "`{}` has an empty shortcut", c.id);
        if let Err(e) = param_keys(c.params) {
            panic!("`{}`: its params doc `{}` is not a list of `name: description` entries: {e}", c.id, c.params);
        }
        assert_eq!(find_command(c.id).map(|f| f.id), Some(c.id));
    }
    let mut ids: Vec<&str> = specs.iter().map(|c| c.id).collect();
    ids.sort_unstable();
    assert_eq!(
        ids,
        [
            "app.version",
            "autoconnect.set",
            "autoconnect.settings",
            "calendar.configure",
            "callout.attach",
            "callout.detach",
            "callout.fields",
            "callout.insert",
            "callout.list",
            "callout.styles",
            "command.batch",
            "comment.add",
            "comment.author",
            "comment.delete",
            "comment.edit",
            "comment.list",
            "comment.markers",
            "comment.next",
            "comment.previous",
            "comment.reply",
            "connector.add",
            "connector.autoconnect",
            "connector.edit_path",
            "connector.line_jumps",
            "connector.neighbour",
            "connector.path",
            "connector.reconnect",
            "connector.reroute",
            "connector.reset",
            "connector.reverse_ends",
            "connector.style",
            "container.add",
            "container.add_member",
            "container.attach_edge",
            "container.auto_resize",
            "container.disband",
            "container.fit",
            "container.heading",
            "container.info",
            "container.lock",
            "container.margin",
            "container.select_contents",
            "container.style",
            "container.styles",
            "data.autolink",
            "data.columns",
            "data.configure_refresh",
            "data.conflicts",
            "data.create_shapes",
            "data.import",
            "data.link",
            "data.preview",
            "data.refresh",
            "data.refresh_status",
            "data.resolve",
            "data.rows",
            "data.set",
            "data.sets",
            "data.unlink",
            "data.view",
            "data_graphic.after_link",
            "data_graphic.apply",
            "data_graphic.define",
            "data_graphic.delete",
            "data_graphic.designs",
            "data_graphic.duplicate",
            "data_graphic.edit",
            "data_graphic.field",
            "data_graphic.fields",
            "data_graphic.item",
            "data_graphic.item_delete",
            "data_graphic.item_move",
            "data_graphic.legend",
            "data_graphic.list",
            "data_graphic.position",
            "data_graphic.remove",
            "data_graphic.rename",
            "document.inspect",
            "document.next_format",
            "document.next_formatting",
            "document.properties",
            "document.set_properties",
            "document.sketch",
            "drawing.compare",
            "edit.copy",
            "edit.copy_drawio",
            "edit.cut",
            "edit.find",
            "edit.paste",
            "edit.paste_external",
            "edit.paste_hyperlink",
            "edit.redo",
            "edit.replace",
            "edit.undo",
            "file.check_compatibility",
            "file.export",
            "file.new",
            "file.open",
            "file.print",
            "file.print_header_footer",
            "file.print_preview",
            "file.save",
            "file.save_as",
            "file.set_print_header_footer",
            "file.status",
            "gantt.chart",
            "gantt.task",
            "garden.repeat",
            "guide.add",
            "guide.delete",
            "guide.list",
            "guide.move",
            "help.search",
            "help.topic",
            "help.topics",
            "hyperlink.add",
            "hyperlink.follow",
            "hyperlink.list",
            "hyperlink.set",
            "insert.picture",
            "layer.add",
            "layer.assign",
            "layer.delete",
            "layer.list",
            "layer.set",
            "list.info",
            "list.insert",
            "list.reorder",
            "master.alt_text",
            "orgchart.arrange",
            "orgchart.change_family",
            "orgchart.change_style",
            "orgchart.import",
            "orgchart.info",
            "orgchart.layout",
            "orgchart.link",
            "orgchart.picture_delete",
            "orgchart.picture_hide",
            "orgchart.picture_set",
            "orgchart.relayout",
            "orgchart.styles",
            "page.add",
            "page.alt_text",
            "page.auto_size",
            "page.avoid_page_breaks",
            "page.background",
            "page.breaks",
            "page.delete",
            "page.design_background",
            "page.design_background_color",
            "page.design_border",
            "page.design_title",
            "page.designs",
            "page.duplicate",
            "page.fit_to_drawing",
            "page.layout",
            "page.move",
            "page.orientation",
            "page.paper",
            "page.presets",
            "page.relayout",
            "page.rename",
            "page.routing",
            "page.ruler_grid",
            "page.ruler_grid_settings",
            "page.scale",
            "page.set_routing",
            "page.setup",
            "page.size",
            "page.spacing",
            "page.type",
            "page.units",
            "page_breaks.set",
            "page_breaks.settings",
            "panel.inspect",
            "process.check_diagram",
            "process.ignore_issue",
            "process.ignore_rule",
            "process.import_rules",
            "process.issue_shapes",
            "process.issues",
            "process.rule_set_enable",
            "process.rule_sets",
            "process.show_ignored",
            "process.stop_ignoring_issue",
            "process.stop_ignoring_rule",
            "report.export",
            "report.list",
            "report.run",
            "review.check_accessibility",
            "sample.list",
            "select.by_region",
            "select.by_type",
            "select.choices",
            "shape.actions",
            "shape.add_to_group",
            "shape.align",
            "shape.allow_themes",
            "shape.alt_text",
            "shape.arc_eccentricity",
            "shape.autospace",
            "shape.behavior",
            "shape.bevel",
            "shape.change",
            "shape.close",
            "shape.combine",
            "shape.connection_edges",
            "shape.connection_points",
            "shape.controls",
            "shape.convert_to_group",
            "shape.delete",
            "shape.draw",
            "shape.drop",
            "shape.duplicate",
            "shape.fit_curve",
            "shape.flip",
            "shape.format",
            "shape.formatting",
            "shape.fragment",
            "shape.glow",
            "shape.gradient",
            "shape.group",
            "shape.intersect",
            "shape.join",
            "shape.line_styles",
            "shape.move",
            "shape.move_control",
            "shape.move_off_page_breaks",
            "shape.offset",
            "shape.order",
            "shape.pin",
            "shape.place",
            "shape.placement",
            "shape.protect",
            "shape.protection",
            "shape.quick_style",
            "shape.quick_styles",
            "shape.reflection",
            "shape.remove_from_group",
            "shape.remove_theme",
            "shape.resize",
            "shape.restore_default_size",
            "shape.rotate",
            "shape.rotate_diagram",
            "shape.rotation_3d",
            "shape.run_action",
            "shape.screen_tip",
            "shape.segment_bend",
            "shape.set_behavior",
            "shape.set_end",
            "shape.set_length",
            "shape.set_screen_tip",
            "shape.set_text",
            "shape.shadow",
            "shape.size",
            "shape.sketch",
            "shape.soft_edges",
            "shape.subtract",
            "shape.transfer_page",
            "shape.trim",
            "shape.ungroup",
            "shape.union",
            "shape.vertex_add",
            "shape.vertex_delete",
            "shape.vertex_move",
            "shape.vertices",
            "shapedata.define",
            "shapedata.list",
            "shapedata.set",
            "shapedata.set_add",
            "shapedata.set_apply",
            "shapedata.set_define",
            "shapedata.set_delete",
            "shapedata.set_rename",
            "shapedata.sets",
            "shapedata.types",
            "sheet.add_row",
            "sheet.add_section",
            "sheet.cell",
            "sheet.delete_row",
            "sheet.delete_section",
            "sheet.evaluate",
            "sheet.read",
            "sheet.sections",
            "sheet.set_cell",
            "sheet.set_cells",
            "snap.at",
            "snap.set",
            "snap.settings",
            "stencil.add_quick",
            "stencil.close",
            "stencil.copy",
            "stencil.icon",
            "stencil.list",
            "stencil.open",
            "stencil.quick",
            "stencil.remove_quick",
            "stencil.reset",
            "stencil.search",
            "swimlane.create",
            "swimlane.direction",
            "swimlane.info",
            "swimlane.insert",
            "swimlane.insert_phase",
            "swimlane.move",
            "swimlane.orientation",
            "swimlane.resize",
            "swimlane.rotate_label",
            "swimlane.style",
            "template.list",
            "text.block",
            "text.block_move",
            "text.block_resize",
            "text.block_rotate",
            "text.box",
            "text.copy",
            "text.field_choices",
            "text.field_sample",
            "text.format",
            "text.insert",
            "text.insert_field",
            "text.settings",
            "text.update_fields",
            "theme.apply",
            "theme.apply_to_new_shapes",
            "theme.color_set",
            "theme.colors",
            "theme.colors_delete",
            "theme.colors_duplicate",
            "theme.colors_edit",
            "theme.colors_new",
            "theme.connectors",
            "theme.effects",
            "theme.embellishment",
            "theme.list",
            "theme.preview",
            "theme.variant",
            "timeline.configure",
            "window.settings",
            "window.settings.set"
        ]
    );
    assert!(find_command("no.such").is_none());
}

/// The keys the params documentation of command `id` names, in order.
fn keys(id: &str) -> Vec<&'static str> {
    param_keys(find_command(id).unwrap().params).unwrap()
}

/// `page.units` takes the units and the page.
#[test]
fn the_params_doc_names_the_keys_of_page_units() {
    assert_eq!(keys("page.units"), ["units", "page"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_page_setup_commands() {
    // Page setup: a page is `page`, left out the first that is not a background; the page list commands name theirs `id`.
    assert_eq!(keys("page.size"), ["preset", "width", "height", "origin_x", "origin_y", "page"]);
    assert_eq!(keys("page.orientation"), ["orientation", "page"]);
    assert_eq!(keys("page.scale"), ["preset", "paper", "paper_unit", "drawing", "drawing_unit", "page"]);
    assert_eq!(keys("page.paper"), ["preset", "kind", "orientation", "page"]);
    assert_eq!(keys("page.auto_size"), ["on", "page"]);
    assert_eq!(keys("page.fit_to_drawing"), ["page"]);
    assert_eq!(keys("page.setup"), ["page"]);
    assert_eq!(keys("page.delete"), ["id"]);
    assert_eq!(keys("page.move"), ["id", "to", "renumber"]);
    assert!(keys("page.presets").is_empty());
}

#[test]
fn the_params_docs_name_the_keys_of_the_page_file_and_batch_commands() {
    assert_eq!(keys("page.add"), ["name", "like", "after", "background"]);
    assert_eq!(keys("page.duplicate"), ["id"]);
    // A page's type and background: the page is `page`, as in the page setup commands.
    assert_eq!(keys("page.type"), ["type", "page"]);
    assert_eq!(keys("page.background"), ["background", "page"]);
    assert_eq!(keys("page.rename"), ["id", "name"]);
    assert_eq!(keys("command.batch"), ["commands", "label"]);
    assert_eq!(keys("document.sketch"), ["on", "amount", "line", "fill", "weight"]);
    assert_eq!(keys("drawing.compare"), ["other", "this_is", "pages", "kinds", "formulas", "limit", "scope", "results"]);
    assert_eq!(keys("file.open"), ["path", "edit_template", "as_copy"]);
    assert_eq!(keys("file.save_as"), ["path", "force", "drop_macros", "drop_objects", "compressed"]);
    assert_eq!(keys("file.save"), ["force"]);
    assert_eq!(keys("file.check_compatibility"), ["path", "drop_macros", "drop_objects", "force"]);
    assert_eq!(keys("file.export"), ["path", "page", "pages", "title", "details", "dpi", "text", "transparent", "compressed"]);
    assert_eq!(keys("report.export"), ["report", "path", "scope", "page", "separator"]);
    assert_eq!(keys("file.print"), ["path", "page", "text", "color", "scope", "view", "shapes", "from", "to"]);
    assert_eq!(keys("file.print_preview"), ["page", "scope", "view", "shapes", "from", "to"]);
    assert!(keys("file.print_header_footer").is_empty());
    assert_eq!(
        keys("file.set_print_header_footer"),
        [
            "header_left",
            "header_center",
            "header_right",
            "footer_left",
            "footer_center",
            "footer_right",
            "header_margin",
            "footer_margin",
            "font_family",
            "font_points",
            "bold",
            "italic",
            "color"
        ]
    );
    assert_eq!(keys("file.new"), ["template", "units", "variant", "wizard", "sample"]);
    assert_eq!(keys("stencil.list"), ["page"]);
    assert_eq!(keys("shape.actions"), ["id", "page"]);
    assert_eq!(keys("shape.run_action"), ["id", "row", "page"]);
    assert_eq!(keys("shape.restore_default_size"), ["id", "page"]);
    for id in ["app.version", "document.inspect", "file.status", "edit.undo", "edit.redo"] {
        assert!(keys(id).is_empty(), "{id}");
    }
}

#[test]
fn the_params_docs_name_the_keys_of_the_shape_and_connector_commands() {
    // The editing commands keep the names of the M3 plan's table; `page` is optional on all but `shape.drop`.
    assert_eq!(keys("shape.drop"), ["master", "stencil", "page", "x", "y", "snap"]);
    assert_eq!(keys("shape.move"), ["ids", "dx", "dy", "page", "keys", "snap"]);
    assert_eq!(keys("shape.resize"), ["id", "ids", "x", "y", "width", "height", "page", "snap"]);
    assert_eq!(keys("shape.delete"), ["ids", "connectors", "page"]);
    assert_eq!(keys("shape.screen_tip"), ["id", "page"]);
    assert_eq!(keys("shape.set_screen_tip"), ["id", "text", "page"]);
    assert_eq!(keys("shape.set_text"), ["id", "text", "start", "end", "page"]);
    assert_eq!(keys("connector.add"), ["from", "to", "page", "snap", "context"]);
    assert_eq!(keys("connector.reconnect"), ["id", "end", "target", "page", "snap"]);
    assert_eq!(keys("connector.reverse_ends"), ["id", "ids", "page"]);
    // The routing styles with a direction and the route a connector has.
    assert_eq!(keys("connector.style"), ["style", "direction", "ids", "page"]);
    assert_eq!(keys("connector.path"), ["id", "page"]);
    assert_eq!(keys("page.routing"), ["page"]);
    // Ruler & Grid: the dialog's five fields on each axis, and the page.
    assert_eq!(keys("page.ruler_grid_settings"), ["page"]);
    assert_eq!(
        keys("page.ruler_grid"),
        [
            "grid_x",
            "grid_y",
            "min_spacing_x",
            "min_spacing_y",
            "grid_origin_x",
            "grid_origin_y",
            "subdivisions_x",
            "subdivisions_y",
            "ruler_zero_x",
            "ruler_zero_y",
            "page"
        ]
    );
    assert_eq!(
        keys("page.set_routing"),
        [
            "style",
            "direction",
            "separate",
            "overlap",
            "appearance",
            "plow",
            "split",
            "between_shapes",
            "shape_size",
            "connector_to_connector",
            "connector_to_shape",
            "page"
        ]
    );
}

#[test]
fn the_params_docs_name_the_keys_of_the_effect_commands() {
    // The five effects beside the shadow. The four a theme answers take `theme`.
    assert_eq!(keys("shape.reflection"), ["ids", "page", "preset", "transparency", "size", "blur", "distance", "theme"]);
    assert_eq!(keys("shape.glow"), ["ids", "page", "preset", "colour", "size", "transparency", "theme"]);
    assert_eq!(keys("shape.soft_edges"), ["ids", "page", "preset", "size", "theme"]);
    assert_eq!(
        keys("shape.bevel"),
        [
            "ids",
            "page",
            "top",
            "top_width",
            "top_height",
            "bottom",
            "bottom_width",
            "bottom_height",
            "depth_colour",
            "depth_size",
            "contour_colour",
            "contour_size",
            "material",
            "lighting",
            "lighting_angle",
            "reset",
            "theme"
        ]
    );
    assert_eq!(keys("shape.rotation_3d"), ["ids", "page", "preset", "x", "y", "z", "perspective", "keep_text_flat", "distance_from_ground", "reset"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_sketch_command() {
    assert_eq!(keys("shape.sketch"), ["ids", "page", "on", "amount", "line", "fill", "weight", "seed", "new_seed", "only", "theme", "from_style"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_arrange_and_format_commands() {
    // The arrange commands take the shapes as `ids`, and the first of them is the primary one for `shape.align`.
    // (row 7: `shape.rotate` takes `snap`, so its params doc names it, between `by` and `page`.)
    assert_eq!(keys("shape.rotate"), ["ids", "angle", "by", "about", "snap", "page"]);
    assert_eq!(keys("shape.flip"), ["ids", "axis", "page"]);
    assert_eq!(keys("shape.order"), ["ids", "to", "page"]);
    assert_eq!(keys("shape.align"), ["ids", "how", "page"]);
    // The format commands: the plan's table, `page` second.
    assert_eq!(
        keys("shape.format"),
        [
            "ids",
            "page",
            "fill",
            "line",
            "weight",
            "pattern",
            "begin_arrow",
            "end_arrow",
            "begin_arrow_size",
            "end_arrow_size",
            "begin_marker",
            "end_marker",
            "dash_style",
            "rounding",
            "fill_transparency",
            "line_transparency",
            "fill_pattern",
            "fill_background",
            "fill_pattern_master",
            "line_pattern_master",
            "line_cap",
            "compound"
        ]
    );
    // The gradient, the shadow and the Quick Styles.
    assert_eq!(keys("shape.gradient"), ["ids", "page", "target", "on", "kind", "origin", "direction", "angle", "rotate_with_shape", "stops"]);
    assert_eq!(keys("shape.shadow"), ["ids", "page", "on", "preset", "color", "transparency", "size", "blur", "angle", "distance", "theme"]);
    assert_eq!(keys("shape.quick_style"), ["ids", "page", "row", "column", "variant"]);
    assert_eq!(keys("shape.quick_styles"), ["ids", "page"]);
    assert_eq!(
        keys("text.format"),
        [
            "ids",
            "page",
            "start",
            "end",
            "font",
            "size",
            "bold",
            "italic",
            "underline",
            "strike",
            "color",
            "align",
            "valign",
            "bullet",
            "indent",
            "case",
            "direction",
            "vertical",
            "position",
            "language",
            "transparency",
            "scale",
            "spacing",
            "ind_left",
            "ind_right",
            "ind_first",
            "space_before",
            "space_after",
            "line_spacing",
            "line_height",
            "bullet_chars",
            "bullet_size",
            "bullet_points",
            "text_position",
            "tabs",
            "tabs_add",
            "tabs_slots",
            "default_tab",
            "margin_left",
            "margin_right",
            "margin_top",
            "margin_bottom",
            "label"
        ]
    );
    assert_eq!(keys("shape.formatting"), ["ids", "page", "start", "end"]);
    // The Insert tab's hyperlinks, fields and characters.
    assert_eq!(keys("insert.picture"), ["path", "x", "y", "width", "height", "page"]);
    assert_eq!(keys("hyperlink.set"), ["id", "links", "page", "label"]);
    assert_eq!(keys("hyperlink.list"), ["id", "page"]);
    assert_eq!(keys("hyperlink.follow"), ["id", "link", "page"]);
    // The Data tab's Shape Data.
    assert_eq!(keys("shapedata.list"), ["id", "hidden", "page"]);
    assert_eq!(keys("shapedata.set"), ["id", "row", "value", "values", "page"]);
    assert_eq!(keys("shapedata.define"), ["id", "fields", "page"]);
    assert_eq!(keys("shapedata.types"), ["page", "calendar"]);
    assert_eq!(keys("text.insert_field"), ["id", "category", "field", "formula", "format", "at", "page"]);
    assert_eq!(keys("text.field_choices"), ["id", "page"]);
    assert_eq!(keys("text.field_sample"), ["id", "category", "field", "formula", "format", "page"]);
    assert_eq!(keys("text.update_fields"), ["id", "page"]);
    assert_eq!(keys("text.insert"), ["id", "text", "at", "page"]);
    // The Insert tab's callouts.
    assert!(keys("callout.styles").is_empty());
    assert_eq!(keys("callout.insert"), ["style", "ids", "x", "y", "text", "page"]);
    assert_eq!(keys("callout.attach"), ["id", "target", "page"]);
    assert_eq!(keys("callout.detach"), ["id", "x", "y", "page"]);
    assert_eq!(keys("callout.list"), ["id", "page"]);
}

/// The data sets.
#[test]
fn the_params_docs_name_the_keys_of_the_data_set_commands() {
    const FILE: [&str; 11] = ["kind", "path", "bytes", "selection", "headers", "delimiter", "encoding", "columns", "filter", "key", "name"];
    assert_eq!(keys("data.import"), FILE);
    assert_eq!(keys("data.preview"), [&FILE[..], &["count"]].concat());
    assert!(keys("data.sets").is_empty());
    assert_eq!(keys("data.rows"), ["set", "from", "count"]);
    assert_eq!(keys("data.set"), ["set", "rename", "remove", "replace_links"]);
    assert_eq!(
        keys("data.columns"),
        ["set", "column", "display_name", "reset_name", "visible", "order", "width", "type", "unit", "currency", "calendar", "lang_id", "hyperlink"]
    );
    assert_eq!(keys("data.view"), ["order", "active", "sort", "refresh_on_open"]);
}

/// Refreshing linked data.
#[test]
fn the_params_docs_name_the_keys_of_the_data_refresh_commands() {
    assert_eq!(keys("data.refresh"), ["sets", "trust", "bytes", "autolink", "page"]);
    assert_eq!(keys("data.configure_refresh"), ["set", "interval", "overwrite", "key", "source"]);
    assert!(keys("data.refresh_status").is_empty());
    assert_eq!(keys("data.conflicts"), ["set"]);
    assert_eq!(keys("data.resolve"), ["set", "action", "shape", "page", "row"]);
}

/// Linking rows to shapes.
#[test]
fn the_params_docs_name_the_keys_of_the_data_linking_commands() {
    assert_eq!(keys("data.link"), ["set", "row", "shapes", "replace", "page"]);
    assert_eq!(keys("data.unlink"), ["shapes", "rows", "set", "page"]);
    assert_eq!(keys("data.autolink"), ["set", "rules", "shapes", "replace", "page"]);
    assert_eq!(keys("data.create_shapes"), ["set", "rows", "master", "stencil", "at", "page"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_shape_data_set_commands() {
    assert!(keys("shapedata.sets").is_empty());
    assert_eq!(keys("shapedata.set_add"), ["name", "source", "shape", "from", "page"]);
    assert_eq!(keys("shapedata.set_rename"), ["name", "to"]);
    assert_eq!(keys("shapedata.set_define"), ["name", "fields"]);
    assert_eq!(keys("shapedata.set_delete"), ["name"]);
    assert_eq!(keys("shapedata.set_apply"), ["sets", "ids", "masters", "remove_existing", "page"]);
}

#[test]
fn the_params_doc_names_the_keys_of_the_data_callout_command() {
    assert_eq!(keys("callout.fields"), ["id", "page", "rows", "separator", "labels"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_control_handle_commands() {
    // The control handles.
    assert_eq!(keys("shape.controls"), ["id", "page"]);
    assert_eq!(keys("shape.move_control"), ["id", "row", "x", "y", "dx", "dy", "page"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_clipboard_group_and_stencil_commands() {
    // The clipboard commands and group and ungroup: the shapes are `ids`, and `edit.paste` takes the place of the copies.
    assert_eq!(keys("list.info"), ["id", "page"]);
    assert_eq!(keys("list.insert"), ["list", "ids", "at", "page"]);
    assert_eq!(keys("list.reorder"), ["list", "ids", "at", "page"]);
    assert_eq!(keys("edit.copy"), ["ids", "page"]);
    assert_eq!(keys("edit.copy_drawio"), ["ids", "page"]);
    assert_eq!(keys("text.copy"), ["id", "page", "start", "end"]);
    // `copy_only` copies what a cut copies, for a window that copies first.
    assert_eq!(keys("edit.cut"), ["ids", "page", "copy_only", "keep_clipboard"]);
    assert_eq!(keys("edit.paste"), ["page", "x", "y", "selected"]);
    assert_eq!(keys("shape.duplicate"), ["ids", "dx", "dy", "page"]);
    assert_eq!(keys("shape.transfer_page"), ["ids", "page", "to", "copy"]);
    assert_eq!(keys("shape.group"), ["ids", "page"]);
    assert_eq!(keys("shape.ungroup"), ["ids", "page"]);
    assert_eq!(keys("shape.rotate_diagram"), ["how", "ids", "page"]);
    assert_eq!(keys("shape.add_to_group"), ["group", "ids", "page"]);
    assert_eq!(keys("shape.remove_from_group"), ["ids", "page"]);
    // The stencil commands.
    assert_eq!(keys("stencil.open"), ["path", "id"]);
    assert_eq!(keys("stencil.close"), ["id"]);
    assert_eq!(keys("stencil.copy"), ["masters", "page"]);
    assert_eq!(keys("stencil.search"), ["text", "mode", "page"]);
    assert_eq!(keys("stencil.quick"), ["stencil", "page"]);
    assert_eq!(keys("stencil.add_quick"), ["stencil", "master", "at"]);
    assert_eq!(keys("stencil.remove_quick"), ["stencil", "master"]);
    assert_eq!(keys("stencil.reset"), ["stencil"]);
    assert_eq!(keys("stencil.icon"), ["stencil", "master"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_template_commands() {
    // File > New uses the catalogue list, with an optional search query.
    assert_eq!(keys("template.list"), ["query"]);
    assert!(keys("sample.list").is_empty());
}

#[test]
fn the_params_docs_name_the_keys_of_the_text_box_and_text_block_commands() {
    // The Text tool's commands: the box is placed by its centre as `shape.drop` places a shape; the block commands name one shape by `id`.
    assert_eq!(keys("text.box"), ["page", "x", "y", "width", "height", "text", "vertical"]);
    // The drawing tools; `begin` and `end` glue the ends of a drawn line.
    assert_eq!(keys("shape.draw"), ["page", "tool", "points", "shift", "tolerance", "smoothing", "continue", "close", "begin", "end"]);
    assert_eq!(keys("shape.close"), ["id", "page"]);
    // Edit Points.
    assert_eq!(keys("shape.vertices"), ["id", "page"]);
    assert_eq!(keys("shape.vertex_move"), ["id", "section", "row", "x", "y", "page"]);
    assert_eq!(keys("shape.vertex_add"), ["id", "x", "y", "section", "reach", "page"]);
    assert_eq!(keys("shape.vertex_delete"), ["id", "section", "row", "page"]);
    assert_eq!(keys("shape.segment_bend"), ["id", "section", "row", "x", "y", "reach", "page"]);
    assert_eq!(keys("shape.arc_eccentricity"), ["id", "section", "row", "angle", "ratio", "page"]);
    // Select by Type, Area Select and Lasso Select.
    assert_eq!(keys("select.by_type"), ["types", "roles", "layers", "page"]);
    assert_eq!(keys("select.by_region"), ["polygon", "rect", "partial", "page"]);
    assert_eq!(keys("select.choices"), ["page"]);
    assert_eq!(keys("text.block"), ["id", "page"]);
    assert_eq!(keys("text.block_move"), ["id", "dx", "dy", "page"]);
    assert_eq!(keys("text.block_resize"), ["id", "x", "y", "width", "height", "page"]);
    assert_eq!(keys("text.block_rotate"), ["id", "angle", "by", "page"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_theme_commands() {
    // The Design tab's Themes and Variants galleries: a page is `page`, as in the page setup commands, and `scope` widens it to every page.
    assert_eq!(keys("theme.list"), ["page"]);
    assert_eq!(keys("theme.apply"), ["theme", "variant", "scope", "page"]);
    assert_eq!(keys("theme.variant"), ["variant", "colors", "styles", "scope", "page"]);
    // The palette of a page's theme and the preview of a theme or a variant on a copy.
    assert_eq!(keys("theme.colors"), ["page"]);
    assert_eq!(keys("theme.colors_new"), ["name", "colors", "scope", "page"]);
    assert_eq!(keys("theme.colors_edit"), ["name", "colors", "new_name"]);
    assert_eq!(keys("theme.colors_duplicate"), ["name"]);
    assert_eq!(keys("theme.colors_delete"), ["name"]);
    // A colour set goes to pages as a theme does, and the preview takes one too.
    assert_eq!(keys("theme.color_set"), ["set", "scope", "page"]);
    // The effects or the connectors of a scheme go to pages as a theme does, and the preview takes either.
    assert_eq!(keys("theme.effects"), ["scheme", "scope", "page"]);
    assert_eq!(keys("theme.connectors"), ["scheme", "scope", "page"]);
    assert_eq!(keys("theme.embellishment"), ["level", "scope", "page"]);
    assert_eq!(keys("theme.apply_to_new_shapes"), ["on"]);
    assert_eq!(keys("theme.preview"), ["theme", "variant", "colors", "styles", "color_set", "effects", "connectors", "scope", "page", "ids"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_size_and_position_commands() {
    // The Size & Position window's commands: the shapes are `ids` where several can be given one thing, `id` for a line; `page` last.
    assert_eq!(keys("shape.pin"), ["ids", "at", "page"]);
    assert_eq!(keys("shape.place"), ["ids", "x", "y", "page", "snap"]);
    assert_eq!(keys("shape.size"), ["ids", "width", "height", "page"]);
    assert_eq!(keys("shape.set_end"), ["id", "end", "x", "y", "page"]);
    assert_eq!(keys("shape.set_length"), ["id", "length", "page"]);
    assert_eq!(keys("shape.placement"), ["ids", "page"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_behavior_commands() {
    // The Behavior dialog's Placement tab: the shapes are `ids`, each box of the tab a key, `page` last.
    assert_eq!(keys("shape.behavior"), ["ids", "page"]);
    assert_eq!(keys("shape.set_behavior"), ["ids", "placement", "route_through_x", "route_through_y", "do_not_move", "allow_on_top", "plow", "page"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_protection_commands() {
    // The Protection dialog: the shapes are `ids`, the locks one object, `page` last.
    assert_eq!(keys("shape.protection"), ["ids", "page"]);
    assert_eq!(keys("shape.protect"), ["ids", "locks", "page"]);
    assert_eq!(keys("shape.allow_themes"), ["ids", "allow", "page"]);
    assert_eq!(keys("shape.remove_theme"), ["ids", "page"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_connection_point_commands() {
    // The shapes are `id` or `ids`, then the page and the minimum distance between points.
    assert_eq!(keys("shape.connection_edges"), ["id", "ids", "page", "min_gap"]);
    // The shapes, what to do, which edge (by number or by a place with its reach), then the page and the minimum distance.
    assert_eq!(keys("shape.connection_points"), ["id", "ids", "action", "edge", "at", "reach", "page", "min_gap"]);
}

#[test]
fn every_command_with_empty_params() {
    let table_ids: Vec<&str> = EMPTY_PARAMS.iter().map(|(id, _)| *id).collect();
    let registered: Vec<&str> = command_specs().iter().map(|c| c.id).collect();
    for id in &registered {
        assert!(table_ids.contains(id), "`{id}` is not in EMPTY_PARAMS: say what `{{}}` does to it");
    }
    for id in &table_ids {
        assert!(registered.contains(id), "`{id}` is in EMPTY_PARAMS but no such command is registered");
    }

    let mut failures = vec![];
    for (id, expected) in EMPTY_PARAMS {
        for params in [json!({}), Value::Null] {
            let mut s = rich_session();
            let before = snapshot(&s);
            let r = s.execute(id, &params);
            match (expected, &r) {
                (WithEmptyParams::Succeeds, Ok(_)) => {}
                (WithEmptyParams::NeedsParams, Err(EngineError::BadParams { .. }))
                | (WithEmptyParams::NeedsAFile | WithEmptyParams::NeedsShapes, Err(EngineError::Failed { .. }))
                | (WithEmptyParams::NothingYet, Err(EngineError::Disabled { .. })) => {
                    if snapshot(&s) != before {
                        failures.push(format!("{id} {params}: failed but changed the session"));
                    }
                }
                _ => failures.push(format!("{id} {params}: expected {expected:?}, got {r:?}")),
            }
            if s.panics_caught() != 0 {
                failures.push(format!("{id} {params}: caught a panic"));
            }
            if let Err(e) = check_session(&s) {
                failures.push(format!("{id} {params}: {e}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn every_command_without_a_document() {
    let mut failures = vec![];
    for c in command_specs() {
        let mut s = Session::isolated();
        let runs = RUNS_WITHOUT_A_DOCUMENT.contains(&c.id);
        let info = s.commands().into_iter().find(|i| i.id == c.id).unwrap();
        let r = s.execute(c.id, &json!({}));
        if NEEDS_PARAMS_WITHOUT_A_DOCUMENT.contains(&c.id) {
            // Enabled, and `{}` is refused for what it lacks: not a refusal for having no document.
            if !info.enabled || !matches!(r, Err(EngineError::BadParams { .. })) || snapshot(&s) != snapshot(&Session::isolated()) {
                failures.push(format!("{}: expected an enabled command that needs params and changes nothing, got {r:?} ({info:?})", c.id));
            }
            continue;
        }
        match (&r, runs) {
            (Ok(_), true) => {
                if !info.enabled {
                    failures.push(format!("{}: ran without a document but is listed as disabled", c.id));
                }
            }
            (Err(EngineError::Disabled { cmd, reason }), false) => {
                if cmd != c.id || info.enabled || info.disabled_reason.as_deref() != Some(reason.as_str()) {
                    failures.push(format!("{}: the error ({cmd}, {reason}) and the command list ({info:?}) disagree", c.id));
                }
                if snapshot(&s) != snapshot(&Session::isolated()) {
                    failures.push(format!("{}: refused but changed the session", c.id));
                }
            }
            _ => failures.push(format!("{}: {} to run without a document, got {r:?}", c.id, if runs { "expected" } else { "not expected" })),
        }
        if s.panics_caught() != 0 {
            failures.push(format!("{}: caught a panic", c.id));
        }
        if let Err(e) = check_session(&s) {
            failures.push(format!("{}: {e}", c.id));
        }
    }
    for id in RUNS_WITHOUT_A_DOCUMENT {
        assert!(find_command(id).is_some(), "`{id}` is in RUNS_WITHOUT_A_DOCUMENT but no such command is registered");
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Text with control characters, as a hostile caller sends for an id or a key: it must never come back
/// raw in an error message.
const HOSTILE_TEXT: &[&str] = &["\u{1b}[2Jevil\nline", "tab\there", "nul\0byte", "\u{7f}del", "\u{85}next line", "\r\n\r\n", "\u{202e}rtl override"];

/// Hostile parameters for a command: not an object, an unknown key, then each documented key set to
/// each junk value, and all of them at once.
fn junk_params(doc: &str) -> Vec<Value> {
    let keys = param_keys(doc).unwrap();
    let junk = junk_values();
    let mut out = vec![Value::Null, json!([]), json!("str"), json!(42), json!({"unknownKey": 1}), json!({"": 1})];
    // Keys made of control characters: they come back in "unknown parameter" errors.
    for key in HOSTILE_TEXT {
        out.push(json!({ *key: 1 }));
    }
    for key in &keys {
        for v in &junk {
            out.push(json!({ *key: v.clone() }));
        }
    }
    if !keys.is_empty() {
        for v in &junk {
            out.push(Value::Object(keys.iter().map(|k| ((*k).to_owned(), v.clone())).collect()));
        }
    }
    out
}

/// Junk inside `command.batch`'s structure, which the plain junk values do not reach.
fn junk_batches() -> Vec<Value> {
    let step = |command: &str, params: Value| json!({"command": command, "params": params});
    vec![
        json!({"commands": [step("command.batch", json!({"commands": []}))]}),
        json!({"commands": [step("page.add", json!({})), step("command.batch", json!({"commands": [step("page.add", json!({}))]}))]}),
        json!({"commands": [{"command": 5}]}),
        json!({"commands": [{"command": "page.add", "params": [1]}]}),
        json!({"commands": [{"command": "page.add", "params": "x"}]}),
        json!({"commands": [{"command": "page.add", "extra": 1}]}),
        json!({"commands": [null, 1, "x", [], {}]}),
        json!({"commands": [step("page.rename", json!({"id": u64::MAX, "name": "x"}))]}),
        json!({"commands": [step("edit.undo", json!({})), step("file.new", json!({}))]}),
        json!({"commands": vec![step("app.version", json!({})); 10_000]}),
        json!({"commands": vec![step("page.add", json!({})); 300]}),
        json!({"commands": vec![step("page.add", json!({"name": "x".repeat(300)})); 3]}),
        // Control characters in a step's command, in a key of its params and in a key of the step.
        json!({"commands": [step(HOSTILE_TEXT[0], json!({}))]}),
        json!({"commands": [step("page.add", json!({}) ), step("page.add", json!({ HOSTILE_TEXT[0]: 1 }))]}),
        json!({"commands": [{"command": "page.add", HOSTILE_TEXT[3]: 1}]}),
        json!({"commands": [step(&format!("{}{}", HOSTILE_TEXT[0].repeat(50), "z".repeat(5000)), json!({}))]}),
    ]
}

#[test]
fn every_command_with_junk_params() {
    type Make = fn() -> Session;
    let states: [(&str, Make); 3] =
        [("no document", Session::isolated), ("a blank document", blank_session), ("history to undo and redo", rich_session)];
    let mut failures = vec![];
    let mut calls = 0usize;
    for (state, make) in states {
        for c in command_specs() {
            let mut cases = junk_params(c.params);
            if c.id == "command.batch" {
                cases.extend(junk_batches());
            }
            for params in cases {
                calls += 1;
                let mut s = make();
                let before = snapshot(&s);
                let r = s.execute(c.id, &params);
                let at = || format!("{} [{state}] {}", c.id, params.to_string().chars().take(120).collect::<String>());
                if let Err(e) = &r
                    && e.to_string().chars().any(char::is_control)
                {
                    failures.push(format!("{}: the error text holds a control character: {:?}", at(), e.to_string()));
                }
                match &r {
                    Err(e) if is_internal(e) => failures.push(format!("{}: PANIC caught: {e}", at())),
                    Err(EngineError::UnknownCommand(_)) => failures.push(format!("{}: the command was not found", at())),
                    Err(_) if snapshot(&s) != before => failures.push(format!("{}: failed but changed the session", at())),
                    Ok(_) if QUERIES.contains(&c.id) && snapshot(&s) != before => failures.push(format!("{}: a query changed the session", at())),
                    _ => {}
                }
                if s.panics_caught() != 0 {
                    failures.push(format!("{}: caught a panic", at()));
                }
                if let Err(e) = check_session(&s) {
                    failures.push(format!("{}: {e}", at()));
                }
            }
        }
    }
    assert!(calls > 500, "only {calls} calls: the sweep has gone thin");
    failures.sort();
    failures.dedup();
    assert!(
        failures.is_empty(),
        "{} failures (of {calls} calls):\n{}",
        failures.len(),
        failures.iter().take(40).cloned().collect::<Vec<_>>().join("\n")
    );
}

/// The model a command made survives DiaCraft's own format (the design's section 10, "Commands"): each sample is run in its session, the drawing is saved as `.diacraft`
/// and opened in a session of its own, and the model after the reopen is the model saved, for a second save of it too. A command whose result the format could not hold would be a drawing that
/// is lost the first time it is saved.
#[test]
fn every_commands_result_survives_a_diacraft_save_and_reopen() {
    let _declared = declared_default_size();
    let dir = crate::native_common::Dir::new();
    let samples = undoable_samples();
    assert!(samples.len() > 40, "the sweep looks at the commands: {}", samples.len());
    for (k, (id, params)) in samples.into_iter().enumerate() {
        let mut s = session_with_history();
        for (setup_id, setup_params) in setup_for(id) {
            run(&mut s, setup_id, setup_params);
        }
        run(&mut s, id, params.clone());
        let first = dir.path(&format!("c{k}.diacraft"));
        // Every Save As writes its time: both saves below read one pinned clock.
        s.pin_clock(Some(crate::native_common::PINNED));
        run(&mut s, "file.save_as", json!({ "path": first }));
        let mut again = Session::isolated();
        again.pin_clock(Some(crate::native_common::PINNED));
        run(&mut again, "file.open", json!({ "path": first }));
        assert!(s.document() == again.document(), "after `{id}` {params}: the model read back is not the model saved");
        check_session(&again).unwrap_or_else(|e| panic!("after `{id}` {params}: {e}"));
        // The reopened drawing saves as the same file, and its second generation is the same model.
        let second = dir.path(&format!("d{k}.diacraft"));
        run(&mut again, "file.save_as", json!({ "path": second }));
        assert!(
            dir.read(&format!("c{k}.diacraft")) == dir.read(&format!("d{k}.diacraft")),
            "after `{id}` {params}: the save after a reopen is another file"
        );
    }
}

/// **The design's section 10, "Commands".** The result of every undoable command is saved as **both foreign formats** and read back through the real readers, and then
/// **across**: the VSDX file is opened and saved as an `.odg`, the `.odg` is opened and saved as a VSDX type. Each save answers the `carried` field, and **none is refused** but for one thing the
/// target cannot represent (the design's short list), refused in words with nothing written: a text on a position's picture. A background page is written as a master page.
#[test]
fn every_commands_result_saves_as_both_foreign_formats_and_reads_back() {
    let _declared = declared_default_size();
    let dir = crate::native_common::Dir::new();
    let samples = undoable_samples();
    assert!(samples.len() > 40, "the sweep looks at the commands: {}", samples.len());
    let made = |id: &str, params: &Value| {
        let mut s = session_with_history();
        for (setup_id, setup_params) in setup_for(id) {
            run(&mut s, setup_id, setup_params);
        }
        run(&mut s, id, params.clone());
        s
    };
    let vsdx_ok = |name: &str, what: &str| {
        diacraft_vsdx::read(&dir.read(name), &diacraft_vsdx::Limits::default())
            .unwrap_or_else(|e| panic!("{what}: the VSDX file does not read: {e}"));
    };
    let odg_ok = |name: &str, what: &str| {
        diacraft_odg::read(&dir.read(name), &diacraft_odg::Limits::default()).unwrap_or_else(|e| panic!("{what}: the .odg does not read: {e}"));
    };
    let mut refused: Vec<String> = Vec::new();
    for (k, (id, params)) in samples.into_iter().enumerate() {
        let what = format!("after `{id}` {params}");
        // From the drawing to a VSDX type, and across to an `.odg`.
        let mut s = made(id, &params);
        run(&mut s, "file.save_as", json!({ "path": dir.path(&format!("v{k}.vsdx")) }));
        vsdx_ok(&format!("v{k}.vsdx"), &what);
        match s.execute("file.save_as", &json!({ "path": dir.path(&format!("v{k}-across.odg")) })) {
            Ok(out) => {
                assert!(out["carried"]["classes"].is_array(), "{what}: {out}");
                odg_ok(&format!("v{k}-across.odg"), &what);
            }
            Err(e) => refused.push(format!("{what}: VSDX to .odg: {e}")),
        }
        check_session(&s).unwrap_or_else(|e| panic!("{what}: {e}"));
        // From the drawing to an `.odg`, and across to a VSDX type.
        let mut t = made(id, &params);
        match t.execute("file.save_as", &json!({ "path": dir.path(&format!("o{k}.odg")) })) {
            Ok(_) => {
                odg_ok(&format!("o{k}.odg"), &what);
                match t.execute("file.save_as", &json!({ "path": dir.path(&format!("o{k}-across.vsdx")) })) {
                    Ok(out) => {
                        assert!(out["carried"]["classes"].is_array(), "{what}: {out}");
                        vsdx_ok(&format!("o{k}-across.vsdx"), &what);
                    }
                    Err(e) => refused.push(format!("{what}: .odg to VSDX: {e}")),
                }
            }
            Err(e) => refused.push(format!("{what}: to .odg: {e}")),
        }
        check_session(&t).unwrap_or_else(|e| panic!("{what}: {e}"));
    }
    // A refusal is for a position that holds a picture: an `.odg` has no place for the text of a picture frame, and the words say so.
    assert!(
        refused.iter().all(|r| r.contains("Nothing was written") && r.contains("`orgchart.picture_") && r.contains("a text on a picture")),
        "{} saves were refused, and not every one for a position's picture, in words:\n{}",
        refused.len(),
        refused.join("\n")
    );
}

#[test]
fn every_command_undoes_exactly() {
    let _declared = declared_default_size();
    let samples = undoable_samples();
    let undoable: Vec<&str> = samples.iter().map(|(id, _)| *id).collect();

    // Every command is looked at: it is undoable (and checked below), a query, or excluded with a reason.
    for c in command_specs() {
        let kinds = [undoable.contains(&c.id), QUERIES.contains(&c.id), EXCLUDED.iter().any(|(id, _)| *id == c.id)];
        assert_eq!(
            kinds.iter().filter(|k| **k).count(),
            1,
            "command `{}` is {} of undoable_samples, QUERIES and EXCLUDED: a command that changes the document goes in undoable_samples \
             with params that succeed, one that only reads goes in QUERIES, and one that cannot be undone goes in EXCLUDED with the reason",
            c.id,
            if kinds.iter().any(|k| *k) { "in more than one" } else { "in none" },
        );
        assert_eq!(c.journal, !QUERIES.contains(&c.id), "`{}`: queries are not journaled, everything else is", c.id);
    }
    for id in QUERIES.iter().copied().chain(EXCLUDED.iter().map(|(id, _)| *id)).chain(undoable.iter().copied()) {
        assert!(find_command(id).is_some(), "`{id}` is listed in the undo sweep but no such command is registered");
    }
    for (id, reason) in EXCLUDED {
        assert!(reason.split_whitespace().count() >= 5, "`{id}` is excluded without a real reason: {reason:?}");
    }

    // A query changes nothing. One that asks about shapes is given the shapes the editing commands start from (1 and 2, and the connector 3).
    for id in QUERIES {
        // A query that needs params or a file of the drawing's own is normally run where its own tests are (`stencil_open.rs`, `save_check_before.rs`); `list.info` is given its list and id below.
        let skipped = EMPTY_PARAMS
            .iter()
            .any(|(i, expected)| i == id && matches!(expected, WithEmptyParams::NeedsParams | WithEmptyParams::NeedsAFile) && *i != "list.info");
        if skipped {
            continue;
        }
        let mut s = rich_session();
        for (setup_id, setup_params) in setup_for(id) {
            run(&mut s, setup_id, setup_params);
        }
        let before = snapshot(&s);
        let params = match *id {
            "data.rows" => json!({"set": 1}),
            "shape.formatting" => json!({"ids": [1, 2, 3]}),
            "list.info" => json!({"id": 1}),
            "process.issue_shapes" => json!({"issue": 1}),
            _ => json!({}),
        };
        run(&mut s, id, params);
        assert_eq!(snapshot(&s), before, "query `{id}` changed the session");
    }

    // An undoable command makes exactly one undo step, and one undo takes back exactly that.
    for (id, params) in samples {
        let mut s = session_with_history();
        for (setup_id, setup_params) in setup_for(id) {
            run(&mut s, setup_id, setup_params);
        }
        let before = s.document().cloned().unwrap();
        let steps = s.history().unwrap().undo_len();

        // No `continue` on a failure: a sample that does not run proves nothing.
        s.execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: the sample params must succeed: {e}"));
        let after = s.document().cloned().unwrap();
        assert_ne!(after, before, "{id} {params}: the sample changed nothing, so undoing it proves nothing");
        assert_eq!(s.history().unwrap().undo_len(), steps + 1, "{id}: exactly one undo step");
        assert_eq!(s.history().unwrap().redo_len(), 0);

        run(&mut s, "edit.undo", json!({}));
        let undone = s.document().unwrap();
        assert_eq!(undone, &before, "{id} {params}: undo must restore the document exactly");
        assert!(
            undone.pages.iter().zip(&before.pages).all(|(a, b)| std::sync::Arc::ptr_eq(a, b)),
            "{id}: undo must bring back the very pages that were there"
        );
        assert_eq!(s.history().unwrap().undo_len(), steps, "{id}");
        assert_eq!(s.history().unwrap().redo_len(), 1, "{id}");

        run(&mut s, "edit.redo", json!({}));
        assert_eq!(s.document(), Some(&after), "{id} {params}: redo must restore the edited document exactly");
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn hostile_command_ids_never_come_back_raw() {
    let mut failures = vec![];
    for id in HOSTILE_TEXT {
        let mut s = crate::blank_session();
        let r = s.execute(id, &json!({}));
        match &r {
            Err(EngineError::UnknownCommand(_)) => {}
            other => failures.push(format!("{id:?}: expected UnknownCommand, got {other:?}")),
        }
        if let Err(e) = r
            && e.to_string().chars().any(char::is_control)
        {
            failures.push(format!("{id:?}: the error text holds a control character: {:?}", e.to_string()));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The params of a call that changes nothing, for the commands whose own sample changes something each time it is run (a move by an amount, a turn by an angle). Every other
/// sample is run again as it stands, which is a call that changes nothing when the command sets and does not add (a format, a size, a name, a connector's end), and one that
/// changes something (a page more, a shape more) when it adds.
const CHANGE_NOTHING: &[(&str, &str)] = &[
    ("shape.move", r#"{"ids": [1], "dx": 0, "dy": 0}"#),
    ("shape.rotate", r#"{"ids": [1], "by": 0}"#),
    ("text.block_move", r#"{"id": 1, "dx": 0, "dy": 0}"#),
    ("text.block_rotate", r#"{"id": 1, "by": 0}"#),
    ("command.batch", r#"{"commands": [{"command": "page.rename", "params": {"id": 1, "name": "First"}}], "label": "Nothing"}"#),
];

/// The keys of an answer that count (or say) what the call changed: a command that changed nothing answers 0 for each, `false`, or an empty list.
const COUNTS_OF_CHANGES: &[&str] = &[
    "moved",
    "resized",
    "styled",
    "formatted",
    "rotated",
    "flipped",
    "changed",
    "changed_pages",
    "written",
    "reset",
    "pinned",
    "sized",
    "renamed",
    "cells_rewritten",
    "shapes_linked",
];

/// The counts an answer gives of what a call changed that are not nothing, as `key: value`.
fn counted_changes(answer: &Value) -> Vec<String> {
    let Some(map) = answer.as_object() else { return Vec::new() };
    map.iter()
        .filter(|(key, value)| {
            COUNTS_OF_CHANGES.contains(&key.as_str())
                && match value {
                    Value::Number(n) => n.as_f64() != Some(0.0),
                    Value::Bool(b) => *b,
                    Value::Array(list) => !list.is_empty(),
                    _ => false,
                }
        })
        .map(|(key, value)| format!("{key}: {value}"))
        .collect()
}

/// What a session shows of its history and of its drawing's being changed: the steps, the revision, whether the drawing is unsaved.
fn history_marks(s: &Session) -> (usize, usize, u64, bool) {
    (s.history().map_or(0, |h| h.undo_len()), s.history().map_or(0, |h| h.redo_len()), s.revision(), s.is_dirty())
}

/// **An edit that leaves the drawing as it was is no undo step, moves no revision and does not make the drawing unsaved, whichever command made it** (a move by nothing and a
/// reconnect to the place the end is at made a step of the history on a drawing that was the same, and a call of the sweep's commands run twice did so all over). Each sample is run, and
/// then run again (or its call that changes nothing, `CHANGE_NOTHING`): when the second call leaves the document as it was it leaves the history, the revision and the unsaved mark as
/// they were, and when it changes the document it is one step and the revision moves. A call that changes nothing counts nothing in its answer (`moved` 0, `changed` false).
#[test]
fn a_call_that_leaves_the_drawing_as_it_was_is_no_step_no_revision_and_no_unsaved_mark() {
    let _declared = declared_default_size();
    let samples = undoable_samples();
    let mut unchanged: Vec<String> = Vec::new();
    let mut failures: Vec<String> = Vec::new();
    for (id, params) in samples {
        let mut s = session_with_history();
        for (setup_id, setup_params) in setup_for(id) {
            run(&mut s, setup_id, setup_params);
        }
        s.execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: the sample params must succeed: {e}"));
        let again = CHANGE_NOTHING.iter().find(|(c, _)| *c == id).map_or_else(|| params.clone(), |(_, p)| serde_json::from_str::<Value>(p).unwrap());
        let (document, marks) = (s.document().cloned().unwrap(), history_marks(&s));
        let Ok(answer) = s.execute(id, &again) else { continue };
        let changed = s.document() != Some(&document);
        let after = history_marks(&s);
        let what = format!("{id} {again} -> {answer}");
        if CHANGE_NOTHING.iter().any(|(c, _)| *c == id) && changed {
            failures.push(format!("{what}: the call that is to change nothing changed the document"));
        }
        if changed {
            if (after.0, after.1) != (marks.0 + 1, 0) || after.2 == marks.2 || !after.3 {
                failures.push(format!("{what}: a call that changed the document is one step and a revision: {marks:?} then {after:?}"));
            }
        } else {
            unchanged.push(id.to_owned());
            let counted = counted_changes(&answer);
            if !counted.is_empty() {
                failures.push(format!("{what}: the document is as it was, and the answer counts a change: {}", counted.join(", ")));
            }
            if after != marks {
                failures.push(format!(
                    "{what}: the document is as it was, and the history, the revision or the unsaved mark moved: {marks:?} then {after:?}"
                ));
            }
        }
        check_session(&s).unwrap_or_else(|e| panic!("{what}: {e}"));
    }
    assert!(unchanged.len() >= 60, "the sweep found only {} calls that change nothing: {unchanged:?}", unchanged.len());
    assert!(failures.is_empty(), "{} of {} calls:\n{}", failures.len(), unchanged.len(), failures.join("\n"));
}

/// The Text dialog's reading.
#[test]
fn the_params_doc_of_text_settings_names_its_keys() {
    assert_eq!(keys("text.settings"), ["ids", "page", "start"]);
}
