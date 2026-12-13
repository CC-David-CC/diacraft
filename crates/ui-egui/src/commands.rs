//! The window's own commands: the ones that change what the window shows and not the document.
//!
//! The engine's registry holds the commands that change the document. These belong to the window (its zoom, its folded
//! panels, which tab is open, which page it shows), so they live here and are reached the same ways: a ribbon button, the
//! control channel's `engine.execute`, a test. `engine.commands` lists both kinds. Each has an id, a label, a parameter
//! doc and an enabled check, as the engine's have, and a key it does not list is an error.
//!
//! The ribbon enables a control only if the command it names is in one of the two registries ([`known`]) and is enabled
//! now ([`DiacraftApp::command_enabled`]); a test walks the ribbon to hold it to that.

use diacraft_engine::doc::WindowFlags;
use diacraft_engine::draw::Op;
use diacraft_engine::{EngineError, Result, find_command, param_keys, shown};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::canvas::page_drawing::DEFAULT_PAGE_INCHES;
use crate::canvas::view::{self, TOP_FLOOR, View};
use crate::state::BackstagePage;

/// A command of the window.
pub struct UiCommand {
    pub id: &'static str,
    pub label: &'static str,
    pub menu: &'static [&'static str],
    pub shortcut: Option<&'static str>,
    /// What it takes, in the engine's format (`none`, or `name: description` entries joined by `;`).
    pub params: &'static str,
}

/// The window's commands, in the order they are listed.
pub const UI_COMMANDS: &[UiCommand] = &[
    UiCommand { id: "view.zoomIn", label: "Zoom In", menu: &["View"], shortcut: Some("Cmd+="), params: "none" },
    UiCommand { id: "view.zoomOut", label: "Zoom Out", menu: &["View"], shortcut: Some("Cmd+-"), params: "none" },
    UiCommand {
        id: "view.zoom",
        label: "Zoom",
        menu: &["View"],
        shortcut: None,
        params: "percent: number, the zoom in percent from 1 to the page's top, at least 1000 (a number past either end stops there); x: number, a screen x to zoom about (optional); y: number, a screen y to zoom about (optional, with x)",
    },
    UiCommand { id: "view.fitPage", label: "Fit Page to Window", menu: &["View"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.find",
        label: "Find",
        menu: &["Home", "Editing", "Find"],
        shortcut: Some("Cmd+F"),
        params: "mode: text, find or replace, default find (or the mode the open dialog has): the dialog to open, a floating window that does not shade the drawing area, and an open one changes to it \
                 and keeps what was typed; what: text, optional, for Find what; with: text, optional, for Replace with; scope: text, optional, selection, page or all; \
                 in: array of text, shape_data, shape_name or user_cell, optional, what the Find dialog looks in (the Replace dialog replaces shape text); \
                 match_case: true or false, optional; whole_words: true or false, optional; \
                 action: text, optional, next, replace or replace_all: does what the button of that name does (Find Next runs `edit.find` from the match the dialog is at, then shows its page and \
                 selects its shape, Replace runs `edit.replace` of that match and goes on, Replace All runs `edit.replace` for every match as one undo step), and the answer's `find` says what it did; \
                 close: true to close the dialog",
    },
    UiCommand { id: "view.fitWidth", label: "Page Width", menu: &["View"], shortcut: None, params: "none" },
    UiCommand {
        id: "view.pageBreaks",
        label: "Page Breaks",
        menu: &["View", "Show"],
        shortcut: None,
        params: "on: true or false, and without it the box is toggled (View, Show, Page Breaks: the drawing's own setting, one `page_breaks.set` which a save keeps and which is no undo step, and on draws the lines where the page passes the printer paper)",
    },
    UiCommand {
        id: "window.relayout",
        label: "Re-Layout Page",
        menu: &["Design", "Layout"],
        shortcut: None,
        params: "style: text, optional, flowchart, hierarchy, compact_tree, radial or circular; direction: text, optional, the direction of the style (page.relayout); alignment: text, optional, for a hierarchy; \
                 spacing: number, optional, paper inches; connector_style: text, optional; appearance: text, optional; apply_routing: true or false, optional; enlarge_page: true or false, optional. \
                 It runs `page.relayout` for the shapes selected on the page on view, or for the whole page when none is, and what is selected stays selected",
    },
    UiCommand {
        id: "window.relayoutOptions",
        label: "More Layout Options",
        menu: &["Design", "Layout"],
        shortcut: None,
        params: "close: true to close the Configure Layout dialog without sending anything, and without it the dialog opens with what the page's layout cells say (Apply and OK run `page.relayout`)",
    },
    UiCommand { id: "window.autoSpace", label: "Auto Space", menu: &["Home", "Arrange", "Position"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.spacingOptions",
        label: "Spacing Options",
        menu: &["Home", "Arrange", "Position"],
        shortcut: None,
        params: "close: true to close the Spacing Options dialog without sending anything, and without it the dialog opens with the page's two spaces (OK runs `page.spacing`)",
    },
    UiCommand {
        id: "arrange.moveOffPageBreaks",
        label: "Move off Page Breaks",
        menu: &["Home", "Arrange", "Position"],
        shortcut: None,
        params: "none",
    },
    UiCommand {
        id: "arrange.avoidPageBreaks",
        label: "Avoid Page Breaks",
        menu: &["Home", "Arrange", "Position"],
        shortcut: None,
        params: "on: true or false, and without it the page's box is toggled (`page.avoid_page_breaks`)",
    },
    UiCommand {
        id: "arrange.rotate_diagram",
        label: "Rotate Diagram",
        menu: &["Home", "Arrange", "Position"],
        shortcut: None,
        params: "how: text, rotate_right, rotate_left, flip_horizontal or flip_vertical: `shape.rotate_diagram` of the shapes selected, or of every joined set of the page when none is",
    },
    UiCommand {
        id: "window.shapeReports",
        label: "Shape Reports",
        menu: &["Review", "Reports"],
        shortcut: None,
        params: "close: pass true to close the Reports dialog, which changes nothing. Otherwise it opens on the first report or keeps the one chosen. (Run opens the Run Report step: \
                 OK with Table on the page calls `report.run` with place true on the page on view for the report chosen, OK with CSV file calls `report.export`, and Close changes nothing); \
                 report: text, optional, the id or the name of a report of `report.list` to choose in the dialog; \
                 run: pass true to open the Run Report step for the report chosen, without which the list of reports is shown",
    },
    UiCommand {
        id: "window.compareDrawings",
        label: "Compare Drawings",
        menu: &["Review", "Compare"],
        shortcut: None,
        params: "other: text, optional, the path of the other drawing, which is compared with the drawing on view at once (what OK of the dialog does, on a copy of the drawing and off the window's thread) and the Compare pane opens, and without it the dialog opens; \
                 this_is: text, optional, newer (the default) or older, which of the two drawings the one on view is (the dialog's Compare type); \
                 scope: text, optional, drawing (the default) or org, which is Compare Organization Data (the dialog is titled so and only the positions of an organization chart are compared); \
                 again: true to compare again with what the last comparison asked (Compare Again); \
                 results: text, optional, a path that ends in .csv: compares again and writes the items there (Save Results, which asks the chooser for the path when the button is pressed); \
                 choose: whole number, optional, the number from 0 of a line of the Compare pane, which is shown (its page is brought up and its shape selected); \
                 close: true to close the dialog and the pane, which changes nothing",
    },
    UiCommand {
        id: "window.quickImport",
        label: "Quick Import",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "close: true to close Quick Import, which changes nothing, and without it the box opens that takes a file (Done imports it with `data.import`, brings up the External Data window, \
                 links the rows to the shapes of the page on view whose text is a value of the data with `data.autolink` when the build has it, and shows how far it got)",
    },
    UiCommand {
        id: "window.dataSelector",
        label: "Custom Import",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "close: true to close the Data Selector, which changes nothing, and without it the Data Selector opens on its first page (its pages choose a file, its worksheet or range or its delimiter, \
                 the columns, rows and key, and Finish sends one `data.import`)",
    },
    UiCommand {
        id: "window.zoomDialog",
        label: "Zoom",
        menu: &["View", "Zoom"],
        shortcut: None,
        params: "close: pass true to close the Zoom dialog without changing the zoom. Otherwise it opens at the current zoom. (OK runs `view.zoom` for a listed percentage or a typed one, \
                 `view.fitWidth` for Page width and `view.fitPage` for Whole page, and Cancel changes nothing)",
    },
    UiCommand {
        id: "window.rulerGrid",
        label: "Ruler & Grid",
        menu: &["View", "Show"],
        shortcut: None,
        params: "close: true to close the Ruler & Grid dialog without sending anything, and without it the dialog opens on the page on view with what its cells say, per axis \
                 (OK sends one `page.ruler_grid` with the fields that were changed and none when nothing was, a value out of range is refused in words with the dialog left open, \
                 and Cancel and Escape send nothing)",
    },
    UiCommand {
        id: "window.colorsDialog",
        label: "More Colors",
        menu: &["Home", "Shape Styles", "Fill"],
        shortcut: None,
        params: "target: text, the colour to choose: fill, line, color (the text), stop_color, line_stop_color, fill_background, shadow_color, glow_colour, depth_colour, contour_colour or background_color (the ground of the page's \
                 background design), which the palette's key names, or theme_accent1 to theme_accent6, theme_dark, theme_light or theme_background (a colour of the New Theme Colors dialog, \
                 which must be open), or data_graphic_fill or data_graphic_text (the fill or the text colour of the row of Color assignments last used in the Edit Item dialog, which must be open), \
                 and without it the dialog is not opened; close: true to close the Colors dialog without changing anything (OK sends one \
                 `format.shape`, `format.text`, `format.gradient`, `format.shadow`, `format.glow`, `format.bevel` or `format.backgroundColor` with the colour as #rrggbb, which is a fixed colour and is the newest of the Recent \
                 Colors, and for a colour of New Theme Colors or of Edit Item it only gives the colour to that dialog, and Cancel and Escape change nothing)",
    },
    UiCommand {
        id: "window.dataGraphicItem",
        label: "Edit Item",
        menu: &["Data", "Data Graphics", "Configure"],
        shortcut: None,
        params: "name: text, the data graphic the item is in (data_graphic.list names them), needed unless close is true; \
                 index: whole number, optional, the item to edit, counting from 1, with the Data field list greyed, and without it the dialog is titled New Item and its OK adds an item; \
                 close: true to close the dialog without changing anything (OK sends one `data_graphic.item` and Cancel and Escape send nothing)",
    },
    UiCommand {
        id: "window.newDataGraphic",
        label: "Create New Data Graphic",
        menu: &["Data", "Advanced Data Linking"],
        shortcut: None,
        params: "close: true to close the New Data Graphic dialog without changing anything, and without it the dialog opens with no item, Far Right and Middle as the default position and both display options clear \
                 (New Item opens Edit Item for a new item and keeps it in the dialog's list, OK and Apply send one `command.batch` named New Data Graphic that makes the data graphic, and with shapes selected \
                 they ask first whether to give it to them in the same undo step, and Cancel and Escape send nothing)",
    },
    UiCommand {
        id: "window.editDataGraphic",
        label: "Edit Data Graphic",
        menu: &["Data", "Advanced Data Linking"],
        shortcut: None,
        params: "name: text, optional, the data graphic of the drawing to open on, as Edit... in the gallery's tile menu does (the shapes selected that have it are the ones Only selected shapes means); \
                 close: true to close the Edit Data Graphic dialog without changing anything, and without it the dialog opens on the data graphic of the first shape selected that has one, and is refused when no \
                 shape selected has one (OK and Apply send one `data_graphic.edit` with the whole list of items, the default position and the two display options, and with Only selected shapes chosen \
                 for the shapes selected when it opened, and Cancel and Escape send nothing)",
    },
    UiCommand {
        id: "window.themeColors",
        label: "Create New Theme Colors",
        menu: &["Design", "Variants", "Colors"],
        shortcut: None,
        params: "edit: text, optional, the name of a set of the drawing's custom theme colors to change in the dialog titled Edit Theme Colors, and without it the dialog titled New Theme Colors \
                 opens with a proposed name and the colours of the page on view, which must have a theme; close: true to close the dialog without changing anything (Apply and OK make the set with \
                 `theme.colors_new`, or change it with `theme.colors_edit`, and give it to the page on view when the page has a theme, and Cancel and Escape send nothing)",
    },
    UiCommand {
        id: "view.pan",
        label: "Pan",
        menu: &["View"],
        shortcut: None,
        params: "dx: number, points to move the page to the right; dy: number, points to move it down",
    },
    UiCommand {
        id: "view.grid",
        label: "Grid",
        menu: &["View", "Show"],
        shortcut: None,
        params: "on: true or false, and without it the grid is toggled",
    },
    UiCommand {
        id: "view.rulers",
        label: "Ruler",
        menu: &["View", "Show"],
        shortcut: None,
        params: "on: true or false, and without it the rulers are toggled",
    },
    UiCommand {
        id: "view.guides",
        label: "Guides",
        menu: &["View", "Show"],
        shortcut: None,
        params: "on: true or false, and without it the guides are toggled",
    },
    UiCommand {
        id: "view.connectionPoints",
        label: "Connection Points",
        menu: &["View", "Visual Aids"],
        shortcut: None,
        params: "on: true or false, and without it the connection points are toggled (on, the connection points of the shapes in view are marked whatever the tool, \
                 and off, only while the Connector tool is on or a connector's end is dragged)",
    },
    UiCommand {
        id: "view.autoConnect",
        label: "AutoConnect",
        menu: &["View", "Visual Aids"],
        shortcut: None,
        params: "on: true or false, and without it the box is toggled (View, Visual Aids, AutoConnect: the drawing's own setting, one `autoconnect.set` which a save keeps, and on means \
                 the pointer resting on a shape shows its four arrows). Refused while the program-wide setting is off",
    },
    UiCommand {
        id: "window.enableAutoConnect",
        label: "Enable AutoConnect",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "on: true or false, and without it the setting is toggled (File, Options, Advanced, Enable AutoConnect: the program-wide setting, on at first and not saved, and off means no \
                 drawing shows arrows and the View box is greyed out)",
    },
    UiCommand {
        id: "window.snapGlue",
        label: "Snap & Glue",
        menu: &["View", "Visual Aids"],
        shortcut: None,
        params: "tab: text, General or Advanced: the Snap & Glue dialog opens on it with the document's settings (OK sends one `snap.set` with what was changed, the options and the six \
                 snap strengths); close: true to close the dialog without sending anything",
    },
    UiCommand {
        id: "window.layerProperties",
        label: "Layer Properties",
        menu: &["Home", "Editing", "Layers"],
        shortcut: None,
        params: "close: true to close the Layer Properties dialog without sending anything, and without it the dialog opens on the layers of the page on view (OK and Apply send one `command.batch` \
                 of `layer.delete`, `layer.set` and `layer.add` for what was changed, and Cancel nothing)",
    },
    UiCommand {
        id: "window.defineShapeData",
        label: "Define Shape Data",
        menu: &["Data", "Show/Hide"],
        shortcut: None,
        params: "set: text, optional, the name of a shape data set, to open the dialog on the set's fields and not a shape's (OK then sends one `shapedata.set_define`, and the Define... button of the Shape \
                 Data Sets window runs it so); \
                 close: true to close the Define Shape Data dialog without sending anything, and without it the dialog opens on the fields of the one shape selected, hidden ones too (OK sends one \
                 `shapedata.define` with the whole list, and Cancel nothing). The shape's right-click menu, Data, Define Shape Data, and the Shape Data window's own menu, open it",
    },
    UiCommand {
        id: "window.dataField",
        label: "Choose Data Field",
        menu: &["Data", "Show/Hide"],
        shortcut: None,
        params: "field: text, optional, the label of a data field of the page on view: it is highlighted in Data Graphic Fields, and the Data Graphics gallery, Position and Configure act on it. \
                 Without it no field is highlighted",
    },
    UiCommand {
        id: "window.dataGraphicPosition",
        label: "Position",
        menu: &["Data", "Data Graphics"],
        shortcut: None,
        params: "horizontal: text, optional, far_left, left_edge, left, center, right, right_edge or far_right; \
                 vertical: text, optional, above, top_edge, top, middle, bottom, bottom_edge or below. \
                 Moves the data graphic items of the field highlighted in Data Graphic Fields, on the shapes selected, to the place or the pair of places given (the presets of the Position menu give both). \
                 Greyed with no shape selected, where `data_graphic.position` without `ids` still moves every shape of the page that shows the field",
    },
    UiCommand { id: "window.dataGraphicConfigure", label: "Configure", menu: &["Data", "Data Graphics"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.renameDataGraphic",
        label: "Rename Data Graphic",
        menu: &["Data", "Data Graphics"],
        shortcut: None,
        params: "name: text, the data graphic of the drawing, not needed with close; \
                 close: true to close the dialog without renaming anything. Opens the Rename Data Graphic dialog, as Rename... in the gallery's tile menu does: its Name box holds the name, OK sends one \
                 `data_graphic.rename` and Cancel nothing",
    },
    UiCommand {
        id: "window.deleteDataGraphic",
        label: "Delete Data Graphic",
        menu: &["Data", "Data Graphics"],
        shortcut: None,
        params: "name: text, the data graphic of the drawing, not needed with close; \
                 close: true to close the question without deleting anything. Asks Yes or No whether to delete a data graphic that shapes use, as Delete in the gallery's tile menu does. Yes sends one \
                 `data_graphic.delete` and No nothing. A data graphic no shape uses is deleted at once",
    },
    UiCommand {
        id: "window.dataGraphicSelect",
        label: "Select Shapes that use this Graphic",
        menu: &["Data", "Data Graphics"],
        shortcut: None,
        params: "name: text, the data graphic of the drawing. It selects the shapes of the page on view that have it, and is refused where none has",
    },
    UiCommand {
        id: "window.addShapeDataSet",
        label: "Add Shape Data Set",
        menu: &["Data", "Show/Hide"],
        shortcut: None,
        params: "close: true to close the Add Shape Data Set dialog without sending anything, and without it the dialog opens (OK sends one `shapedata.set_add`, and Cancel nothing). The Add... button of the \
                 Shape Data Sets window opens it",
    },
    UiCommand {
        id: "window.deleteShapeDataSet",
        label: "Delete Shape Data Set",
        menu: &["Data", "Show/Hide"],
        shortcut: None,
        params: "name: text, the set to ask about, not needed with close; \
                 close: true to close the question without deleting anything. Asks Yes or No whether to delete the set, as the Delete button of the Shape Data Sets window does (Yes sends one \
                 `shapedata.set_delete`, No nothing)",
    },
    UiCommand {
        id: "window.askShapeData",
        label: "Ask for Shape Data",
        menu: &["Data", "Show/Hide"],
        shortcut: None,
        params: "id: whole number, the shape (not needed with close); page: whole number, optional, the id of the page (default: the page on view); close: true to close the card without sending anything. \
                 Opens the card a drop asks, which lists the fields of the shape that have Ask on drop with an editor of each type (OK sends one `shapedata.set` of the values changed, and Cancel nothing). \
                 It opens nothing for a shape none of whose fields asks, and the Shapes window runs it after each drop",
    },
    UiCommand {
        id: "window.linkData",
        label: "Link Data",
        menu: &["Data", "Advanced Data Linking"],
        shortcut: None,
        params: "set: whole number, optional, the id of a data set as data.sets lists it (default: the tab in front, else the first data set); \
                 close: true to close the wizard without sending anything, and without it the Automatic Link wizard opens (its first page asks which shapes, all of the page's or the \
                 ones selected, its second which Data Column equals which Shape Field and whether to Replace existing links, and Finish sends one `data.autolink`)",
    },
    UiCommand { id: "window.refreshAll", label: "Refresh All", menu: &["Data", "External Data"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.refreshData",
        label: "Refresh Data",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "set: whole number, optional, the id of a data set as data.sets lists it, which is selected in the list; \
                 close: true to close the box, which changes nothing, and without it the Refresh Data box opens (it lists each data set with when it was last refreshed and how its last refresh went, and has \
                 Refresh, Refresh All, Stop, Configure..., Show this dialog box on file open, Close and Help)",
    },
    UiCommand {
        id: "window.configureRefresh",
        label: "Configure Refresh",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "set: whole number, optional, the id of a data set as data.sets lists it (default: the tab in front, else the first data set); \
                 close: true to close the box without sending anything, and without it Configure Refresh opens (OK sends one `data.configure_refresh`, and Change Data Source... first warns that \
                 replacing the source might break existing shape links and then opens the Data Selector on its file page)",
    },
    UiCommand {
        id: "window.autolinkAfterRefresh",
        label: "Autolink After Refresh",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "on: true or false, optional, whether Autolink After Refresh is ticked, and without it the box is turned the other way. While it is ticked the refreshes the window makes ask \
                 `data.refresh` to link the rows they add to shapes of the page on view, by the rules of the data set's last Link Data run, and the Automatic Link wizard opens when it has none",
    },
    UiCommand {
        id: "window.selectMatchingRow",
        label: "Select Matching Row",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "set: whole number, optional, the id of a data set; shape: whole number, optional, the shape in conflict; \
                 page: whole number, optional, the id of the page of the shape. Left out, the shape selected in the Refresh Conflicts pane, else the first shape whose row cannot be told from another; \
                 close: true to close the box, and without it the box opens that lists the rows the shape could be linked to (OK sends one `data.resolve` with action row)",
    },
    UiCommand {
        id: "window.linkRow",
        label: "Link to Selected Shapes",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "set: whole number, the id of a data set as data.sets lists it (not needed with close); \
                 row: whole number, the id of a row of it as data.rows lists it (not needed with close); \
                 shapes: array of 1 to 4096 whole numbers, optional, the shapes to link to the row (default: the shapes selected); \
                 page: whole number, optional, the id of the shapes' page (default: the page on view); \
                 replace: true or false, optional, as data.link takes it. Left out, a shape that holds another row of the set is asked about where the set's link replace rule is prompt \
                 (Replace links the shapes and Cancel changes nothing), and otherwise nothing is asked; \
                 close: true to close the question without linking",
    },
    UiCommand { id: "window.unlinkFromRow", label: "Unlink from Row", menu: &["Data", "External Data"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.assignLayer",
        label: "Assign to Layer",
        menu: &["Home", "Editing", "Layers"],
        shortcut: None,
        params: "close: true to close the Assign to Layer dialog without sending anything, and without it the dialog opens for the shapes selected, each layer ticked, clear or mixed by how many of them \
                 are on it (OK sends one `command.batch` of `layer.add` and `layer.assign` for what was changed, and Cancel nothing)",
    },
    UiCommand {
        id: "window.containerAdd",
        label: "Add Container",
        menu: &["Insert", "Diagram Parts", "Container"],
        shortcut: None,
        params: "style: text, optional, one of the ids container.styles lists (default strip): the container goes round the shapes selected and holds them, or with none selected an empty one is dropped in the \
                 middle of the view, and the new container is selected",
    },
    UiCommand {
        id: "window.containerDo",
        label: "Container",
        menu: &["Container Format"],
        shortcut: None,
        params: "op: text, what to do to the containers selected (add_member: to the shapes selected): style, heading, margin, fit, auto_resize, lock, disband, select_contents or add_member; \
                 value: text, optional, what the operation takes: a style id (style), top or right or bottom or left or rotate (heading), none or narrow or medium or wide or inches (margin), \
                 none or expand or fit (auto_resize)",
    },
    UiCommand {
        id: "window.connectionPointsDo",
        label: "Double or Halve Connection Points",
        menu: &["Home", "Tools"],
        shortcut: None,
        params: "action: text, double or halve (the engine's `shape.connection_points`: double puts a new point in the middle of every portion of the edge and moves no old point, and halve takes away the points of \
                 the newest doubling and never an original point); \
                 target: text, optional, pointer (the default: the edge under the pointer, else every edge of the shapes selected, as Ctrl+Alt+K and Ctrl+Alt+Shift+K do) or all (every edge of the shapes selected, as \
                 the ribbon's rows do) or menu (the edge at the right click that opened the menu, else every edge, as the right-click rows do). \
                 It is refused in words when it would change nothing (the rows are greyed then), and the status bar says what changed",
    },
    UiCommand {
        id: "window.connectionMinGap",
        label: "Minimum Distance Between Doubled Connection Points",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "inches: number, paper inches from 0.01 to 2 (0.254 mm to 50.8 mm), the least distance between the points a doubling makes: an edge whose new points would be closer is not doubled. \
                 The program-wide setting, 3 mm at first, saved with the person's settings and no edit of the drawing, sent as `min_gap` with every doubling and read for every enabled state (File, Options, Advanced)",
    },
    UiCommand {
        id: "window.recentNumber",
        label: "Show This Number of Recent Documents",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "count: whole number from 0 to 50, how many recent drawings the File views show: Home the first ten at most, the Open view this many, and 0 none, \
                 while the list keeps every entry and the favourites show whatever the number. The program-wide setting, 50 at first, saved with the person's settings (File, Options, Advanced)",
    },
    #[cfg(not(target_arch = "wasm32"))]
    UiCommand {
        id: "window.recoveryInterval",
        label: "AutoRecover Interval",
        menu: &["File", "Options", "Save"],
        shortcut: None,
        params: "minutes: whole number from 0 to 120, how many minutes pass between the desktop program's recovery copies of a drawing with unsaved changes, and 0 writes none. The Save page's box takes 1 to 120 and its check box maps to 0. The person's setting, 10 at first, saved with the settings (File, Options, Save)",
    },
    #[cfg(not(target_arch = "wasm32"))]
    UiCommand { id: "window.recover", label: "Recover Drawings", menu: &["File"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.swimlaneDo",
        label: "Swimlanes",
        menu: &["Cross-Functional Flowchart"],
        shortcut: None,
        params: "op: text, what to do to the lane, the phase or the structure selected, or to the page's first structure with none selected: insert (a swimlane before or after the lane selected, or at the end), \
                 separator (splits the phase selected, or the last), orientation, direction (the structure runs from the left or from the right, `swimlane.direction`, one undo step \"Change Direction\"), rotate_label, earlier or later (the lane selected one place along its list), or style (the Style gallery's look on the \
                 structure, `swimlane.style`, one undo step \"Apply Style\"); value: text, optional, before or after (insert), horizontal or vertical (orientation), left_to_right or right_to_left (direction) or one of the Style gallery's ids, such as \
                 no-fill-1 or side-fill-2 (style), and the new lane or phase is selected",
    },
    UiCommand {
        id: "window.orgChartDo",
        label: "Org Chart",
        menu: &["Org Chart"],
        shortcut: None,
        params: "op: text, what the Org Chart tab does: layout, relayout, style, family, arrange, picture, picture_delete or picture_hide; \
                 value: text, optional, what the operation takes: one of the six layouts of orgchart.layout (layout), default or an id of orgchart.styles (style), an id of orgchart.change_family (family), or horizontal, vertical_right, vertical_left or inherit (arrange, to the position selected); \
                 path: text, optional, the picture file (picture, to the position selected: without it the file chooser is shown, as Insert, Pictures does). The page is the one on view",
    },
    UiCommand {
        id: "window.orgChartAutoLayout",
        label: "Apply Automatic Layouts to Shape Styles",
        menu: &["Org Chart", "Shapes", "Change Style"],
        shortcut: None,
        params: "on: true or false, and without it the mark is turned. Checked, a family chosen in Change Style is laid out again as a second undo step, Layout, after Apply Style, \
                 and cleared, every position keeps its centre. The mark is the window's own (provisional), checked when the window opens",
    },
    UiCommand {
        id: "window.ribbon",
        label: "Collapse the Ribbon",
        menu: &["Window"],
        shortcut: Some("Cmd+F1"),
        params: "collapsed: true or false, and without it the ribbon is toggled",
    },
    UiCommand {
        id: "window.shapes",
        label: "Shapes Window",
        menu: &["View", "Task Panes"],
        shortcut: None,
        params: "shown: true or false, and without it the Shapes window is toggled",
    },
    UiCommand {
        id: "window.stencil",
        label: "Show a Stencil",
        menu: &["View", "Task Panes"],
        shortcut: None,
        params: "stencil: text, the id or the name of a stencil in `stencil.list`: the Shapes window shows its masters",
    },
    UiCommand {
        id: "window.shapeFilter",
        label: "Filter this stencil",
        menu: &["Window", "Shapes"],
        shortcut: None,
        params: "query: text, case-insensitive substring of current stencil master names (scan at most 4096 input Unicode characters, CR/LF become spaces, other controls are removed, then cap at 128 Unicode characters)",
    },
    UiCommand {
        id: "shapes.search",
        label: "Search for Shapes",
        menu: &["Home", "Shapes", "More Shapes"],
        shortcut: None,
        params: "text: text, optional, the words to look for in the names and search words of the masters of every stencil (at most 128 characters, whole words, any case): the results are shown as the stencil `search`, one heading for each stencil with a match in the order of the names, each showing its first four results in the order of theirs (`shapes.moreResults` shows more), and blank text clears the search and shows the stencil that was shown before it (without `text`, the words of the last search are searched again); mode: text, optional, `all` (the default, a master must have every word) or `any` (one word is enough)",
    },
    UiCommand {
        id: "shapes.moreResults",
        label: "More Results",
        menu: &["Home", "Shapes", "More Shapes"],
        shortcut: None,
        params: "stencil: text, the id of a stencil that has results in the search that is shown (a group of `stencil.search`): its heading shows up to 20 of them, and a second call shows the rest. Refused in words when no search is shown, the stencil has no result or all of its results are shown",
    },
    UiCommand {
        id: "shapes.openStencil",
        label: "Open Stencil",
        menu: &["Home", "Shapes", "More Shapes"],
        shortcut: None,
        params: "path: text, optional, the stencil file (.diacraft-stencil, .vssx or .vssm) to open, and without it the file dialog is shown (the stencil is then the one the Shapes window shows)",
    },
    UiCommand {
        id: "shapes.closeStencil",
        label: "Close Stencil",
        menu: &["Home", "Shapes", "More Shapes"],
        shortcut: None,
        params: "id: text, the id of an open stencil (see `stencil.list`), a built-in one or one opened from a file: it leaves the title list, and More Shapes opens a built-in one again",
    },
    UiCommand {
        id: "shapes.retryStencil",
        label: "Try Again",
        menu: &["Home", "Shapes", "More Shapes"],
        shortcut: None,
        params: "id: text, the id of a built-in stencil whose file could not be loaded in the browser (the Shapes window shows why, under its title): the file is asked for once more, and the gallery shows Loading until it comes. Refused in words for a stencil that has not failed",
    },
    UiCommand {
        id: "shapes.moveStencil",
        label: "Move Stencil",
        menu: &["Home", "Shapes", "More Shapes"],
        shortcut: None,
        params: "id: text, the id of a stencil in the title list (not Quick Shapes or the search results); to: whole number, optional, the place it takes among the stencils from 0; by: whole number, optional, how many places it moves, negative for up: give to or by, one of them",
    },
    UiCommand { id: "shapes.insertSelected", label: "Insert Selected Shapes", menu: &["Home", "Shapes"], shortcut: None, params: "none" },
    UiCommand {
        id: "shapes.copy",
        label: "Copy Masters",
        menu: &["Home", "Shapes"],
        shortcut: None,
        params: "master: text, optional, the id of one master to copy, and without it the masters selected in the Shapes window are copied; stencil: text, optional, the id of the stencil of master as shape.drop takes it",
    },
    UiCommand {
        id: "window.shapesFloat",
        label: "Float the Shapes Window",
        menu: &["View", "Task Panes"],
        shortcut: None,
        params: "floating: true or false, and without it a docked Shapes window floats and a floating one docks",
    },
    UiCommand {
        id: "window.shapesTips",
        label: "Show Shapes Window ScreenTips",
        menu: &["View", "Task Panes"],
        shortcut: None,
        params: "shown: true or false, and without it the tooltips of the Shapes window's tiles are turned on or off",
    },
    UiCommand {
        id: "window.screentipStyle",
        label: "ScreenTip Style",
        menu: &["File", "Options", "General"],
        shortcut: None,
        params: "style: descriptions, names or none. What the tips of the ribbon, the Quick Access Toolbar, menus and the File view show: the feature descriptions and Learn more (the default), the names and why a control is off, or no tip. One of the person's settings",
    },
    UiCommand {
        id: "window.otherTips",
        label: "Show Other ScreenTips",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "shown: true or false, and without it the setting is turned on or off. The tips that neither the ScreenTip style nor Show Shapes window ScreenTips governs: those of the status bar, the panes, the page tabs, the dialogs and the hover texts a drawing carries. One of the person's settings, on at first",
    },
    UiCommand {
        id: "window.tipKeys",
        label: "Show Shortcut Keys in ScreenTips",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "shown: true or false, and without it the setting is turned on or off: whether the title of a tip says its key in brackets. One of the person's settings, on at first",
    },
    UiCommand {
        id: "window.collapseSearch",
        label: "Collapse the Search Box by Default",
        menu: &["File", "Options", "General"],
        shortcut: None,
        params: "on: true or false, and without it the setting is turned on or off: the title bar's search box shrinks to a magnifier. One of the person's settings, off at first",
    },
    UiCommand {
        id: "window.newScreenOnLaunch",
        label: "Show New Screen on Launch",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "on: true or false, and without it the setting is turned on or off. One of the person's settings, off at first, and it takes effect at the next start (File, Options, Advanced)",
    },
    UiCommand {
        id: "window.statusBar",
        label: "Customize Status Bar",
        menu: &["Window"],
        shortcut: None,
        params: "item: text, an item of the Customize Status Bar menu by its name or its key (page_number, width, height, length, angle, language, permissions, macro_recording, upload_status, zoom_to_fit, pan_zoom_window, switch_windows, view_shortcuts, zoom_slider or zoom); shown: true or false, and without it the item is turned (one of the person's settings, and nothing of the drawing)",
    },
    UiCommand {
        id: "window.tab",
        label: "Open a Ribbon Tab",
        menu: &["Window"],
        shortcut: None,
        params: "tab: text, the label of the tab (Home, Insert, ...)",
    },
    UiCommand { id: "window.theme", label: "Theme", menu: &["Window"], shortcut: None, params: "theme: text, light or dark" },
    UiCommand {
        id: "window.backstage",
        label: "File View",
        menu: &["File"],
        shortcut: None,
        params: "page: text, Home, New, Open (not in the browser version), Info or Print to open the File view on it, or close to leave it",
    },
    UiCommand {
        id: "window.customProperties",
        label: "Custom Properties...",
        menu: &["File"],
        shortcut: None,
        params: "close: true to close the Custom Properties dialog without sending anything, and without it the dialog opens on the drawing's custom properties (OK sends one \
                 `document.set_properties` with the rows changed, and Cancel nothing)",
    },
    UiCommand {
        id: "window.openView",
        label: "Open",
        menu: &["File"],
        shortcut: Some("Cmd+O"),
        // The File view opens on its Open page with the Recent place chosen and the first recent drawing focused; Ctrl+F12 runs file.open's dialog. Not in the browser
        // version, which has no Open page: there Ctrl+O is the page's file chooser.
        params: "none",
    },
    UiCommand {
        id: "window.recent",
        label: "Recent Drawings",
        menu: &["File", "Open"],
        shortcut: None,
        params: "action: text, list, open or remove. list answers the recent drawings, newest first, as drawings (each with path, name, at and favorite) and count, and through the control \
                 channel with --automation-read-root only those inside the read roots. open opens the drawing at path as file.open does, with no question about unsaved changes and nothing put \
                 on the list (only what a person opens in the window is listed). remove takes path off the list of recent drawings and the favourites, and leaves the file where it is; \
                 path: text, the drawing's path as the list keeps it, for open and remove",
    },
    UiCommand {
        id: "window.templateDetail",
        label: "Template Detail",
        menu: &["File", "New"],
        shortcut: None,
        params: "template: text, optional, the id of a template in template.list: the File view opens on New with the detail of that template in place of the gallery (the page a press on its \
                 tile shows: Create makes the drawing and Close goes back); close: true to go back to the gallery",
    },
    UiCommand {
        id: "window.sampleDetail",
        label: "Sample Detail",
        menu: &["File", "New"],
        shortcut: None,
        params: "sample: text, optional, the id of a sample in sample.list: the File view opens on New, Sample Diagrams, with the information pane of that sample (Open makes the drawing \
                 and Close goes back); close: true to close the information pane",
    },
    UiCommand {
        id: "print.set",
        label: "Print Settings",
        menu: &["File", "Print"],
        shortcut: None,
        params: "printer: text, the name of a printer in the window state's print.printers, or `pdf` to save what would be printed as a file; \
                 copies: whole number, 1 to 999; collate: true or false; two_sided: text, default, off, long or short; \
                 color: text, color or grayscale; \
                 pages: text, what to print, all (Print All Pages), current (Print Current Page), view (Current View, the part of the page on view the drawing area shows), selection (Print Selection, the shapes selected on the page on view, refused with nothing selected) or custom (Custom Print, the pages from `from` to `to`); \
                 from: whole number, Custom Print's first page, counted from 1 among the pages that print, and giving it chooses Custom Print; \
                 to: whole number, Custom Print's last page, at most the number of pages that print, and giving it chooses Custom Print; \
                 sheet: whole number, the sheet to show in the preview, from 1; zoom: number of percent from 25 to 400, or the text `fit`",
    },
    UiCommand {
        id: "print.start",
        label: "Print",
        menu: &["File", "Print"],
        shortcut: None,
        params: "path: text, the file to write when the destination is a PDF a program names it, and the window opens no dialog for it. Leave it out when the destination is a printer",
    },
    UiCommand {
        id: "window.headerFooter",
        label: "Edit Header & Footer",
        menu: &["File", "Print"],
        shortcut: None,
        params: "close: true to close the Edit Header & Footer dialog without sending anything, and without it the dialog opens on the drawing's print header and footer (OK sends \
                 one `file.set_print_header_footer` with what was changed, and Cancel nothing)",
    },
    UiCommand {
        id: "window.developer",
        label: "Show the Developer Tab",
        menu: &["Window"],
        shortcut: None,
        params: "on: true or false, and without it the tab is toggled",
    },
    UiCommand {
        id: "window.developerMode",
        label: "Run in Developer Mode",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "on: true or false, and without it the setting turns the other way. One of the person's settings, off at first and kept with them, and in no drawing. It is not the Developer tab, which `window.developer` shows",
    },
    UiCommand {
        id: "window.keyTips",
        label: "KeyTips",
        menu: &["Window"],
        shortcut: None,
        params: "show: true or false, optional. true shows the first level of the ribbon's KeyTips as the key that shows them does (over the File view, that view's boxes), false hides the boxes of whatever level shows with the menu or folded group's card they are in, and without it they turn the other way (on a Mac desktop only once window.macKeyTips chose a key, and not with a dialog or Presentation Mode over the window)",
    },
    UiCommand {
        id: "window.macKeyTips",
        label: "Show KeyTips With",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "key: off, option or shift_option. What shows the ribbon's KeyTips on a Mac: nothing (the default), a tap of Option, or a tap of Shift with Option. One of the person's settings, in the desktop version on a Mac only",
    },
    UiCommand {
        id: "window.shapesheet",
        label: "Show ShapeSheet",
        menu: &["Developer", "Shape Design"],
        shortcut: None,
        params: "of: text, shape or page or document or style or master, and without it the sheet of the first shape selected, or of the page on view when none is; \
                 id: whole number, the shape (of shape), or the shape of the master (of master); \
                 page: whole number, the page of the shape, or the page itself (of page), default the page on view; \
                 style: whole number, the style (of style); \
                 master: whole number, the master (of master), whose page sheet opens unless id names a shape of it. \
                 It opens the sheet in a tab of the sheet area, or brings forward the tab that shows that sheet already, and gives the sheet the focus",
    },
    UiCommand {
        id: "window.sheetTab",
        label: "Show a ShapeSheet Tab",
        menu: &["Developer", "Shape Design"],
        shortcut: None,
        params: "tab: whole number from 0, or text, the title of the tab: the tab comes on top",
    },
    UiCommand {
        id: "window.sheetClose",
        label: "Close a ShapeSheet Tab",
        menu: &["Developer", "Shape Design"],
        shortcut: None,
        params: "tab: whole number from 0, or text, the title of the tab, and without it the tab on top: the tab closes, and the sheet area goes with the last one",
    },
    UiCommand {
        id: "window.sheetDock",
        label: "Dock the ShapeSheet",
        menu: &["Developer", "Shape Design"],
        shortcut: None,
        params: "at: text, below or beside or fill: where the sheet area sits (beside is shown below while the middle band is narrower than 640 points)",
    },
    UiCommand {
        id: "window.sheetView",
        label: "Formulas and Values",
        menu: &["ShapeSheet Design", "View"],
        shortcut: None,
        params: "formulas: true or false, whether a cell box shows its formula; values: true or false, whether it shows its value (both are on at first, and at least one stays on)",
    },
    UiCommand {
        id: "window.sheetSections",
        label: "Show Sections",
        menu: &["ShapeSheet Design", "View"],
        shortcut: None,
        params: "shown: array of text, the names of the sections to show, as the sheet names them (Shape Transform, Geometry1, User), the others being hidden, and without it every section shows",
    },
    UiCommand {
        id: "window.sheetCollapse",
        label: "Fold or Open a Section",
        menu: &["ShapeSheet Design", "View"],
        shortcut: None,
        params: "section: text, the name of a section of the sheet on top, in any letter case; open: true or false, and without it the section is folded or opened the other way",
    },
    UiCommand {
        id: "window.sheetSelect",
        label: "Select a Cell of the ShapeSheet",
        menu: &["ShapeSheet Design", "View"],
        shortcut: None,
        params: "cell: text, the reference of a cell as `sheet.read` gives it in `ref` (Width, Geometry1.X2, Prop.Cost.Value), or with section the name of a cell of it; \
                 section: text, the name of a section of the sheet on top; \
                 row: whole number or text, a row of the section as `sheet.read` gives it (a number, or a name), and with no cell the whole row is selected. \
                 The selection is brought on view",
    },
    UiCommand {
        id: "window.sheetEdit",
        label: "Edit a ShapeSheet Cell",
        menu: &["ShapeSheet Design", "Editing"],
        shortcut: None,
        params: "text: text, the formula to type in the selected cell: it begins an edit there, or replaces the text of the edit that is open; \
                 commit: true, the edit is committed as the formula bar's accept does it (one sheet.set_cell, the selection stays); \
                 cancel: true, the edit is given up and nothing is sent. \
                 With none of them an edit begins on the formula's own text. What the engine answered is in the answer's sheet.last: a refused text is an answer, with its words and the fault marked, and the edit stays open",
    },
    UiCommand {
        id: "window.sheetInsertRow",
        label: "Insert a ShapeSheet Row",
        menu: &["ShapeSheet Design", "Rows"],
        shortcut: None,
        params: "at: text, after or before, optional: where the new row goes beside the selected row, after it (the default, the ribbon's Insert) or before it (the right-click menu's Insert Row), and with a header or a cell of the \
                 section's own selected the row goes at the end. It sends one sheet.add_row for the section of the selected cell or row (one undo step), selects the new row and says what it did in the footer, and a refusal is said \
                 there and in sheet.last",
    },
    UiCommand { id: "window.sheetDeleteRow", label: "Delete a ShapeSheet Row", menu: &["ShapeSheet Design", "Rows"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.sheetInsertSection",
        label: "Insert a ShapeSheet Section",
        menu: &["ShapeSheet Design", "Sections"],
        shortcut: None,
        params: "sections: array of text, optional, the labels of the sections to insert as sheet.sections lists them in can_add (Scratch, Shape Data, Geometry, Ellipse, Infinite Line), inserted with no card by one command.batch of \
                 sheet.add_section (one undo step), and without it the Insert Section card opens, whose OK sends the same batch for the boxes ticked and whose Cancel sends nothing; \
                 close: true to close the card without sending anything",
    },
    UiCommand {
        id: "window.sheetDeleteSection",
        label: "Delete a ShapeSheet Section",
        menu: &["ShapeSheet Design", "Sections"],
        shortcut: None,
        params: "none",
    },
    UiCommand {
        id: "window.sheetEditFormula",
        label: "Edit a ShapeSheet Formula",
        menu: &["ShapeSheet Design", "Editing"],
        shortcut: None,
        params: "text: text, optional, the formula to put in the Edit Formula card, which opens on the selected cell when it is not open; \
                 commit: true to commit what the card holds as OK does (one sheet.set_cell with force, and a refused text keeps the card open with the fault marked and the engine's words); \
                 close: true to close the card as Cancel does. With none of them the card opens on the selected cell's formula",
    },
    UiCommand {
        id: "window.sheetAddRow",
        label: "Add a Row to a ShapeSheet Section",
        menu: &["ShapeSheet Design", "Editing"],
        shortcut: None,
        params: "section: text, Prop or Hyperlink or Actions (or their labels Shape Data and Hyperlinks): a row is added at the end of that section of the sheet on top, as the Editing group's Shape Data, Link and Shape Action do, \
                 and the section is made first, with its one row, when the sheet has none",
    },
    UiCommand { id: "window.insertPage", label: "Insert Page", menu: &["Page"], shortcut: None, params: "none" },
    UiCommand { id: "page.select", label: "Go to Page", menu: &["Page"], shortcut: None, params: "id: whole number, the id of the page to show" },
    UiCommand { id: "tool.pointer", label: "Pointer Tool", menu: &["Home", "Tools"], shortcut: Some("Cmd+1"), params: "none" },
    UiCommand { id: "tool.connector", label: "Connector Tool", menu: &["Home", "Tools"], shortcut: Some("Cmd+3"), params: "none" },
    UiCommand {
        id: "window.pane",
        label: "Task Pane",
        menu: &["View", "Show", "Task Panes"],
        shortcut: None,
        params: "pane: text, size_position, format_shape, pan_zoom, drawing_explorer, shape_data, shape_data_sets, comments, accessibility, issues, help, compare, data_graphic_fields, external_data or refresh_conflicts (or the pane's title, Size & Position and so on): the pane at the right of the drawing area (external_data is the External Data window, which is shown where it docks, as window.externalData shows it); \
                 shown: true to open it, false to close it, and without it the pane is toggled",
    },
    UiCommand {
        id: "window.externalData",
        label: "External Data Window",
        menu: &["Data", "Show/Hide"],
        shortcut: None,
        params: "shown: true to show the External Data window, false to close it, and without it and without dock the window is toggled; \
                 dock: text, optional, bottom (below the drawing, the default) or right (a pane of the right dock): moves the window there, open or closed as it is, and a new window docks where it was put last",
    },
    UiCommand {
        id: "window.externalDataArrange",
        label: "Arrange External Data",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "column: text, optional, the identity of a column of the data set as data.sets lists it, to arrange the rows by it, and left out or null for Original Order, the data set's own order. \
                 Choosing the column the rows are arranged by turns them the other way, and arranging is not a step of Undo; \
                 set: whole number, optional, the id of the data set (default: the tab in front)",
    },
    UiCommand {
        id: "window.showLinkedRow",
        label: "Show Linked Row",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "id: whole number, optional, a shape linked to a row of a data set (default: the one shape selected); \
                 page: whole number, optional, the id of the shape's page (default: the page on view); \
                 set: whole number, optional, the id of the data set whose row to go to (default: the first in the order of the tabs that the shape is linked to). \
                 Shows the External Data window with the tab of the row's data set in front, and selects that row alone and scrolls it into view",
    },
    UiCommand {
        id: "window.columnSettings",
        label: "Column Settings...",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "set: whole number, optional, the id of the data set (default: the tab in front). Opens the Column Settings dialog of that data set, its first column highlighted; \
                 close: true to close the dialog without sending anything",
    },
    UiCommand {
        id: "window.externalDataSelect",
        label: "Select External Data Rows",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "rows: array of whole numbers, optional, the ids of rows of the data set as data.rows lists them, to select alone, and a row that is not there is refused. The first one is the focus row \
                 unless the focus row is among them. Give rows or all and not both. Selecting is no step of Undo; \
                 all: true, optional, selects every row of the data set; \
                 set: whole number, optional, the id of the data set (default: the tab in front)",
    },
    UiCommand {
        id: "window.showLinkedShapes",
        label: "Linked Shapes",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "set: whole number, optional, the id of the data set (default: the tab in front); \
                 row: whole number, optional, the id of a row of it (default: the focus row of the tab); \
                 shape: whole number, optional, a shape the row is linked to. It is shown on its page, which comes to the front, and selected alone. Left out, every shape the row is linked to on the page \
                 on view is selected, which is More... of the row menu's Linked Shapes; \
                 page: whole number, optional, the id of the shape's page (default: the page that holds the link, and with no shape the page on view)",
    },
    UiCommand {
        id: "window.renameDataSet",
        label: "Rename Data Source",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "set: whole number, optional, the id of the data set (default: the tab in front). Shows the External Data window and opens an editor in the data set's tab, holding its name. \
                 Enter sends one data.set with rename, Escape keeps the old name, and an empty name and the name of another data set are refused; \
                 close: true to close the editor without sending anything",
    },
    UiCommand {
        id: "window.sourceProperties",
        label: "Source Properties...",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "set: whole number, optional, the id of the data set (default: the tab in front). Opens Source Properties, which says what kind of source the data set was read from, where it is, when it was last \
                 read and how many rows it holds and how many are linked, and sets its display name and the rule for linking a row to a shape that holds another row of the data set \
                 (OK sends one step of Undo); \
                 close: true to close the dialog without sending anything",
    },
    UiCommand {
        id: "window.help",
        label: "Help",
        menu: &["Help"],
        shortcut: Some("F1"),
        params: "topic: text, optional, the id of the topic to open (an id that is not one opens the help home with a line saying so), and without it, with nothing else, the help home; \
                 anchor: text, optional, a heading of the topic; search: text, optional, words to search the topics for; back: true to go back one place of the pane's history; \
                 forward: true to go forward one; close: true to close the Help pane. It opens the Help pane at the right of the drawing area, and answers what the pane shows",
    },
    UiCommand {
        id: "window.contextHelp",
        label: "Help on This",
        menu: &["Help"],
        shortcut: None,
        params: "place: text, optional, a place of the help map to open the help of (ribbon:Control, group:Group, tab:Tab, dialog:id, dialog:id/tab, pane:word, backstage:Page, \
                 window:area or cmd:command), and without it the place F1 would take now: the dialog on view, else the control, else the pane or area with the keyboard \
                 or the pointer, else the help home. It opens the Help pane, a dialog staying open, and answers what the pane shows with the place it took as `context`",
    },
    UiCommand {
        id: "window.masterHelp",
        label: "Help on a Master",
        menu: &["Help"],
        shortcut: None,
        params: "master: text, what shape.drop takes as the master; stencil: text, optional, the id of its stencil as shape.drop takes it. It opens the Help pane on the topic of stencils and \
                 masters, the Help of a master's menu in the Shapes window. For a master that names a help file of its own the pane says that DiaCraft does not open it, and the \
                 answer gives the name as `masterHelp`",
    },
    UiCommand {
        id: "window.search",
        label: "Search",
        menu: &["Help"],
        shortcut: Some("Alt+Q"),
        params: "query: text, optional, the words to put in the title bar's Search box, at most 255 characters (a longer text is cut), and without it the box keeps what it holds; \
                 run: whole number, optional, the row of the list to run, counted from 0, as Enter on it would (a row that asks a person for a file is not run); \
                 close: true to close the list and empty the box, and without it the list is opened and the answer lists the rows as the box shows them, each with its kind (command, menu, help or drawing), label, place, id, enabled, reason and key",
    },
    UiCommand {
        id: "window.altText",
        label: "Edit Alt Text",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "of: text, optional, shape (the default) or page. A shape opens the Format Shape pane at its Alt Text section with the Title box ready for typing, and a page opens Page Setup on its Alt Text tab. \
                 The shape's right-click menu and the Add Alt Text fix of the Accessibility pane run it; \
                 id: whole number, optional, the shape when of is shape. It is shown and selected on its page. The default is the shapes selected, and with none the command is refused; \
                 page: whole number, optional, the id of the page (default: the page on view for a page, and the page that holds the shape for a shape)",
    },
    UiCommand {
        id: "window.showFinding",
        label: "Show Accessibility Finding",
        menu: &["Review", "Accessibility"],
        shortcut: None,
        params: "rule: text, the id of the finding's rule as review.check_accessibility gives it (alt_text_missing_on_shape and the others). The finding's page is shown, its shape selected and the Accessibility pane opened; \
                 page: whole number, the id of the finding's page; \
                 shape: whole number, optional, the id of the finding's shape (a finding of a page has none); \
                 row: optional, the row of a hyperlink finding as the check gives it",
    },
    UiCommand { id: "window.checkDiagram", label: "Check Diagram", menu: &["Process", "Diagram Validation"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.showIssue",
        label: "Show Issue",
        menu: &["Process", "Diagram Validation"],
        shortcut: None,
        params: "issue: whole number, the id of the issue as process.issues lists it. The issue's page is shown, its shape selected (an issue of a page selects none) and the Issues pane opened with the issue marked",
    },
    UiCommand {
        id: "window.ignoreIssue",
        label: "Ignore This Issue",
        menu: &["Process", "Diagram Validation"],
        shortcut: None,
        params: "rule: true or false, whether the issue selected in the Issues pane or its rule is meant; on: true to ignore, false to stop ignoring. It is refused in words when no issue is selected or the issue is in the state the choice leads to",
    },
    UiCommand {
        id: "window.showIgnoredIssues",
        label: "Show Ignored Issues",
        menu: &["Process", "Diagram Validation"],
        shortcut: None,
        params: "on: true or false, optional, whether the ignored issues are listed, and without it the other way than it is now (process.show_ignored)",
    },
    UiCommand {
        id: "window.newComment",
        label: "New Comment",
        menu: &["Review", "Comments"],
        shortcut: None,
        params: "id: whole number, optional, the shape the comment is for (default: the shape selected when one is, else the page); page: whole number, optional, the id of the page (default: the page on view). \
                 Opens the Comments pane with a box for the comment, and the comment is made by `comment.add` when it is posted",
    },
    UiCommand {
        id: "window.editText",
        label: "Edit Text",
        menu: &["Home", "Tools"],
        shortcut: None,
        params: "id: whole number, optional, a shape of the page on view, which is selected (default: the one shape selected). \
                 Opens the shape's text for editing in the drawing, as F2 and a double click do: all of its characters selected, the edit ended by Escape, Ctrl+Enter or a click away, \
                 and one `shape.set_text` sent when the text changed (a group whose IsTextEditTarget is FALSE opens the member on top of it). Refused in words with nothing or several \
                 shapes selected and no id, for a guide, and for a text that is locked (LockTextEdit)",
    },
    UiCommand {
        id: "window.showComment",
        label: "Show Comment",
        menu: &["Review", "Comments"],
        shortcut: None,
        params: "comment: whole number, the comment to show: its page is shown, its shape selected, its card opened in the Comments pane",
    },
    UiCommand {
        id: "window.stepComment",
        label: "Step Through Comments",
        menu: &["Review", "Comments"],
        shortcut: None,
        params: "forward: true for the next comment, false for the previous one, from the comment that is open (`comment.next` and `comment.previous` say how they are ordered)",
    },
    UiCommand {
        id: "window.paneDock",
        label: "Dock a Pane",
        menu: &["View", "Show", "Task Panes"],
        shortcut: None,
        params: "pane: text, the pane to put in a space (it is opened if it is not open); \
                 with: text, optional, another pane that is open: the pane shares its space, with tabs along the bottom, and without it the pane takes a space of its own at the bottom of the stack",
    },
    UiCommand {
        id: "window.paneTab",
        label: "Show a Pane's Tab",
        menu: &["View", "Show", "Task Panes"],
        shortcut: None,
        params: "pane: text, an open pane that shares a space with others: its tab comes to the top of the space",
    },
    UiCommand {
        id: "window.paneMove",
        label: "Move a Pane's Space",
        menu: &["View", "Show", "Task Panes"],
        shortcut: None,
        params: "pane: text, an open pane; up: true to move its space one place up the stack, false to move it one place down",
    },
    UiCommand {
        id: "window.explorerBranch",
        label: "Fold or Unfold a Branch of Drawing Explorer",
        menu: &["View", "Show", "Task Panes"],
        shortcut: None,
        params: "branch: text, foreground_pages, background_pages, styles, masters, fill_patterns, line_patterns or line_ends (or its title); \
                 open: true to unfold it, false to fold it, and without it the branch is toggled",
    },
    UiCommand { id: "tool.area_select", label: "Area Select", menu: &["Home", "Editing", "Select"], shortcut: None, params: "none" },
    UiCommand { id: "tool.lasso_select", label: "Lasso Select", menu: &["Home", "Editing", "Select"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.selectByType",
        label: "Select by Type",
        menu: &["Home", "Editing", "Select"],
        shortcut: None,
        params: "close: true to close the dialog without selecting, and without it the Select by Type dialog opens (the seven types, the two roles and the layers of the page on view, each ticked or not: \
                 OK is quiet until something is ticked and then sends one `edit.selectByType` with what is ticked, Cancel and Escape select nothing)",
    },
    UiCommand {
        id: "window.protection",
        label: "Protection",
        menu: &["Developer", "Shape Design"],
        shortcut: None,
        params: "close: true to close the dialog without writing, and without it the Protection dialog opens on the shapes selected: under Protect, the boxes Width, Height, \
                 Aspect ratio, X position, Y position, Rotation, Begin point, End point, Text, Format, From selection, From deletion, From group formatting, From replacement, \
                 From theme colors, From theme effects, From theme fonts, From theme connectors and From theme index, each ticked, clear or mixed as the shapes' locks say \
                 (`shape.protection`), with All and None. OK sends one `shape.protect` with the boxes that changed, Cancel and Escape write nothing",
    },
    UiCommand {
        id: "edit.selectByType",
        label: "Select by Type",
        menu: &["Home", "Editing", "Select"],
        shortcut: None,
        params: "types: array of words, optional, any of shape, group, guide, ole, metafile, bitmap and ink: the shapes of any of these types are selected; \
                 roles: array of words, optional, connector and container; \
                 layers: array of layer names or numbers, optional (the numbers being the IX of the page's layers). \
                 The shapes of the page on view that the engine's `select.by_type` takes for them are selected, with no dialog, and at least one list must be given",
    },
    UiCommand {
        id: "edit.selectRegion",
        label: "Select in a Region",
        menu: &["Home", "Editing", "Select"],
        shortcut: None,
        params: "polygon: array of [x, y] pairs, inches from the page's left and bottom edges, the region, the last point joining the first; \
                 rect: array of four numbers [x0, y0, x1, y1], inches, instead of polygon; \
                 partial: true or false, optional (default: the window's option, `window.selectPartially`): also the shapes the region touches and not only those wholly inside it; \
                 add: true to keep what is selected and add the shapes after it. \
                 The shapes of the page on view that the engine's `select.by_region` takes are selected, as a net or a loop with the pointer does",
    },
    UiCommand {
        id: "window.selectPartially",
        label: "Select shapes partially within area",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "on: true or false, and without it the setting is toggled (File, Options, Advanced, Select shapes partially within area: the program-wide setting, off at first and not saved, \
                 and on means that a net, Area Select and Lasso Select also select the shapes they touch)",
    },
    // The Insert tab.
    UiCommand {
        id: "window.insertPicture",
        label: "Pictures",
        menu: &["Insert", "Illustrations"],
        shortcut: None,
        params: "path: text, optional, the picture file (PNG, JPEG, GIF, BMP, TIFF, EMF, WMF, SVG or SVGZ), which `insert.picture` puts on the page on view and which becomes the selection, with no dialog \
                 (without it the desktop's file chooser is shown, and the file chosen is inserted the same way)",
    },
    UiCommand {
        id: "window.dropFiles",
        label: "Drop Files",
        menu: &["File"],
        shortcut: None,
        params: "paths: array of text, the files dropped, at most 8 of which are taken, each read under the automation roots as file.open reads it; \
                 x: number, optional, the window point of the drop from the left in logical pixels, with y (the browser's rule: a picture's middle goes under that point, held to the page); \
                 y: number, optional, from the top. With no point, as the desktop's drop: the middle of the part of the page the window shows. A drawing among them opens (with no dialog) \
                 and a picture (PNG, JPEG, GIF, BMP, TIFF, EMF, WMF, SVG or SVGZ) is placed on the page in view with an undo step of its own. Answers {placed: [{path, page, id}], opened: [path], refused: [{path, says}]}",
    },
    UiCommand {
        id: "window.callout",
        label: "Callout",
        menu: &["Insert", "Diagram Parts"],
        shortcut: None,
        params: "style: text, optional, the id of a tile of callout.styles (default: the first): adds a callout of that style for each shape selected on the page on view, tied to it, or, with no shape \
                 selected, one tied to nothing at the middle of the drawing area (`callout.insert`), and the callouts made become the selection",
    },
    UiCommand {
        id: "window.calloutFields",
        label: "Configure Callout",
        menu: &["Insert", "Diagram Parts"],
        shortcut: None,
        params: "id: whole number, optional, a data callout of the page on view (default: the one shape selected): opens the Configure Callout dialog, which lists the Shape Data of the shape the \
                 callout is tied to with a box each (OK sends one `callout.fields`, Cancel and Escape change nothing), or says why there is nothing to ask when the callout is tied to no shape, \
                 and close: true to close the dialog",
    },
    UiCommand {
        id: "window.hyperlinks",
        label: "Link",
        menu: &["Insert", "Links"],
        shortcut: Some("Cmd+K"),
        params: "close: true to close the Hyperlinks dialog without sending anything, and without it the dialog opens for the shapes selected: on the hyperlinks of one shape (OK sends one \
                 `hyperlink.set` with the list), or on one new row for several (OK sends one `hyperlink.add`, which adds the rows to every shape and keeps the links each has, passing over \
                 a shape on a locked layer with a notice), and Cancel sends nothing. A program gives links to shapes with `hyperlink.add` and no dialog",
    },
    UiCommand {
        id: "window.screenTip",
        label: "ScreenTip",
        menu: &["Insert", "Text"],
        shortcut: None,
        params: "close: true closes the ScreenTip dialog without changing a shape. Otherwise opens it for the one shape selected. OK sends shape.set_screen_tip. A program can set that cell without a dialog.",
    },
    UiCommand {
        id: "window.followLink",
        label: "Follow Hyperlink",
        menu: &["Insert", "Links"],
        shortcut: None,
        params: "id: whole number, the shape whose link is followed: `hyperlink.follow` says where it goes and a link of this drawing shows its page (and selects its shape). A web, FTP or mail address \
                 is answered with opened false and a note and is not opened, since only a person's click opens one. A program started with --automation-open-links has it opened under the same rules \
                 and is answered opened true",
    },
    UiCommand {
        id: "window.field",
        label: "Field",
        menu: &["Insert", "Text"],
        shortcut: None,
        params: "close: true to close the Field dialog without sending anything, and without it the dialog opens for the text box that is open (the field goes where the caret is) or the one shape selected \
                 (the field goes at the end of its text), and OK sends one `text.insert_field`",
    },
    UiCommand {
        id: "window.symbols",
        label: "More Symbols",
        menu: &["Insert", "Text"],
        shortcut: None,
        params: "close: true to close the Symbol dialog without inserting, and without it the dialog opens for the text box that is open or the one shape selected (Insert sends `text.insert`, or \
                 `shape.set_text` over the characters selected in the box)",
    },
    UiCommand {
        id: "window.symbol",
        label: "Symbol",
        menu: &["Insert", "Text"],
        shortcut: None,
        params: "text: text, the characters to put in, with no dialog, where the caret of the open text box is (over the characters selected in it) or at the end of the text of the one shape selected",
    },
    UiCommand { id: "tool.text", label: "Text Tool", menu: &["Home", "Tools"], shortcut: Some("Cmd+2"), params: "none" },
    UiCommand { id: "tool.vertical_text", label: "Vertical Text Box Tool", menu: &["Insert", "Text"], shortcut: None, params: "none" },
    UiCommand { id: "tool.text_block", label: "Text Block Tool", menu: &["Home", "Tools"], shortcut: Some("Cmd+Shift+4"), params: "none" },
    // The six drawing tools: Home, Tools, Drawing Tools, with the keys.
    UiCommand { id: "tool.rectangle", label: "Rectangle Tool", menu: &["Home", "Tools", "Drawing Tools"], shortcut: Some("Cmd+8"), params: "none" },
    UiCommand { id: "tool.ellipse", label: "Ellipse Tool", menu: &["Home", "Tools", "Drawing Tools"], shortcut: Some("Cmd+9"), params: "none" },
    UiCommand { id: "tool.line", label: "Line Tool", menu: &["Home", "Tools", "Drawing Tools"], shortcut: Some("Cmd+6"), params: "none" },
    UiCommand { id: "tool.freeform", label: "Freeform Tool", menu: &["Home", "Tools", "Drawing Tools"], shortcut: Some("Cmd+5"), params: "none" },
    UiCommand { id: "tool.arc", label: "Arc Tool", menu: &["Home", "Tools", "Drawing Tools"], shortcut: Some("Cmd+7"), params: "none" },
    UiCommand { id: "tool.pencil", label: "Pencil Tool", menu: &["Home", "Tools", "Drawing Tools"], shortcut: Some("Cmd+4"), params: "none" },
    UiCommand { id: "draw.closeShape", label: "Close Shape", menu: &["Draw", "Create"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.freeformSmoothing",
        label: "Freeform Smoothing",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "smoothing: number, 0 to 10, how much a stroke of the Freeform tool is smoothed before its curve is fitted (the window's own setting, 5 at first and not saved, and only \
                 read when it is left out); \
                 percent: number, 0 to 100, the old name and scale of the same setting, still taken as an alias (give either `smoothing` or `percent`, not both)",
    },
    UiCommand {
        id: "format.rotateText",
        label: "Rotate Text",
        menu: &["Home", "Paragraph"],
        shortcut: None,
        params: "by: number, degrees on the page, counterclockwise: the text block of every shape selected is turned by this much about its pin (90 is the Rotate Text button)",
    },
    UiCommand {
        id: "window.pageSetup",
        label: "Page Setup",
        menu: &["Design", "Page Setup"],
        shortcut: None,
        params: "tab: text, Print Setup, Page Size, Drawing Scale, Page Properties, Layout and Routing or Alt Text: the Page Setup dialog opens on it for the page on view (the dialog changes nothing until its OK); \
                 page: whole number, optional, the id of the page to set up instead of the page on view, or with new the page whose setup the new page takes; \
                 new: text, optional, background or foreground: the dialog is for a page of that type that is not made yet, named Background-N for a background page or Page-N for a foreground page, for the first N no page has, and the name stays when the Type is switched, and its OK adds the page with what the dialog holds, in one undo step, where Cancel adds nothing; \
                 close: true to close the dialog without sending anything",
    },
    UiCommand {
        id: "window.textDialog",
        label: "Text",
        menu: &["Home", "Font"],
        shortcut: None,
        params: "tab: text, Font, Character, Paragraph, Text Block, Tabs or Bullets: the Text dialog opens on it for the shapes selected, or for the characters selected in the text box that is open (OK sends one `text.format` with what was changed, and Cancel nothing); \
                 close: true to close the dialog without sending anything",
    },
    UiCommand {
        id: "window.reorderPages",
        label: "Reorder Pages",
        menu: &["Page"],
        shortcut: Some("Cmd+Alt+P"),
        params: "close: true to close the Reorder Pages dialog, and without it the dialog opens",
    },
    UiCommand {
        id: "window.copyPagePicture",
        label: "Copy Page as Picture",
        menu: &["Page"],
        shortcut: None,
        params: "page: whole number, optional, the id of the page to copy (the page on view when left out, a background page and a page with no shapes too): the whole page on its paper with its backgrounds behind it goes on the system clipboard as pictures alone, whatever is selected, and the shapes do not go. The drawing does not change and the call is no undo step",
    },
    UiCommand {
        id: "edit.select",
        label: "Select Shapes",
        menu: &["Home", "Editing"],
        shortcut: None,
        params: "ids: array of whole numbers, the shapes of the page shown to select (an empty array clears the selection)",
    },
    UiCommand { id: "edit.selectAll", label: "Select All", menu: &["Home", "Editing"], shortcut: Some("Cmd+A"), params: "none" },
    UiCommand {
        id: "format.shape",
        label: "Format Selected Shapes",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "fill: text, optional, the fill as a colour #RRGGBB or none (with nothing selected, every key sets what the next shapes drawn take, as document.next_format does, one undo step); \
                 line: text, optional, the line as a colour #RRGGBB or none; \
                 weight: number, optional, the thickness of the line in points on the paper; \
                 pattern: whole number, optional, the line pattern from 0 (no line) to 23; \
                 begin_arrow: whole number, optional, the line end at the start of the line from 0 to 45; \
                 end_arrow: whole number, optional, the line end at the end of the line from 0 to 45; \
                 begin_arrow_size: whole number, optional, how big the line end at the start is, from 0 (very small) to 6 (colossal), 2 being medium; \
                 end_arrow_size: whole number, optional, how big the line end at the end is, from 0 (very small) to 6 (colossal), 2 being medium; \
                 begin_marker: text, optional, one of DiaCraft's line ends at the start of the line by its id (shape.line_styles lists them), not with begin_arrow; \
                 end_marker: text, optional, one of DiaCraft's line ends at the end of the line by its id, not with end_arrow; \
                 dash_style: text, optional, one of DiaCraft's dash styles by its id, not with pattern; \
                 rounding: number, optional, the radius that rounds the corners in inches; \
                 fill_transparency: number, optional, how see-through the fill is, from 0 to 100 percent; \
                 line_transparency: number, optional, how see-through the line is, from 0 to 100 percent; \
                 fill_pattern: whole number, optional, the fill pattern from 1 (solid) to 24 (hatches and stipples); \
                 fill_background: text, optional, the colour between the marks of a pattern as #RRGGBB; \
                 fill_pattern_master: text, optional, the id of a fill pattern master of a built-in stencil, which the Pattern fill list offers while its stencil is open; \
                 line_pattern_master: text, optional, the id of a line pattern master of a built-in stencil, which the Dash type list offers while its stencil is open; \
                 line_cap: text, optional, round, flat or square; \
                 compound: text, optional, single, double, thick_thin, thin_thick or triple",
    },
    UiCommand {
        id: "format.gradient",
        label: "Gradient Fill",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "target: text, optional, fill (the default) or line: which gradient is set; \
                 on: boolean, optional, false to turn the gradient off, and anything else given turns it on; \
                 kind: text, optional, linear, radial, rectangular or path, with origin; \
                 origin: text, optional, where a radial or rectangular gradient starts: center, top_left, top_right, bottom_left or bottom_right, and for a radial one also top or bottom; \
                 direction: whole number, optional, from 0 to 13: the layout and its origin as FillGradientDir holds them; \
                 angle: number, optional, degrees clockwise from the right as seen on the page, for a linear gradient; \
                 rotate_with_shape: boolean, optional, whether a fill's gradient turns with the shape; \
                 stops: array, optional, from 2 to 10 objects {position: from 0 to 1, color: #RRGGBB, transparency: from 0 to 100 percent}, which replace the stops the shape has; \
                 stop: whole number, optional, the stop edited by stop_color, stop_position, stop_transparency or remove_stop (the one the Format Shape pane has selected when it is left out); \
                 stop_color: text, optional, the colour of that stop as #RRGGBB; \
                 line_stop_color: text, optional, the same for the line's gradient; \
                 stop_position: number, optional, its place from 0 to 1; \
                 stop_transparency: number, optional, its transparency from 0 to 100 percent; \
                 add_stop: boolean, optional, true to add a stop in the widest gap, in the colour between its neighbours; \
                 remove_stop: boolean, optional, true to take that stop away",
    },
    UiCommand {
        id: "format.shadow",
        label: "Shadow",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "on: boolean, optional, false to take the shadow away, and anything else given turns it on; \
                 preset: text, optional, none, bottom_right, bottom, bottom_left, right, center, left, top_right, top or top_left; \
                 color: text, optional, the colour of the shadow as #RRGGBB; \
                 shadow_color: text, optional, the same (what the palette of the Format Shape pane sends); \
                 transparency: number, optional, from 0 to 100 percent; \
                 size: number, optional, in percent of the shape, from 0 to 200; \
                 blur: number, optional, in points on the paper, from 0 to 100; \
                 angle: number, optional, degrees clockwise from the right as seen on the page; \
                 distance: number, optional, in points on the paper, from 0 to 1000",
    },
    UiCommand {
        id: "format.reflection",
        label: "Reflection",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "preset: text, optional, none to take the reflection away: shape.reflection of the shapes selected, whose other keys these are; \
                 transparency: number, optional, from 0 to 100 percent; \
                 size: number, optional, how much of the shape the copy shows, from 0 to 100 percent; \
                 blur: number, optional, in points on the paper, from 0 to 100; \
                 distance: number, optional, the gap below the shape in points on the paper, from 0 to 100",
    },
    UiCommand {
        id: "format.glow",
        label: "Glow",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "preset: text, optional, none to take the glow away: shape.glow of the shapes selected, whose other keys these are; \
                 colour: text, optional, the colour of the glow as #RRGGBB; \
                 glow_colour: text, optional, the same (what the palette of the Format Shape pane sends); \
                 size: number, optional, in points on the paper, from 0 (none) to 150; \
                 transparency: number, optional, from 0 to 100 percent",
    },
    UiCommand {
        id: "format.softEdges",
        label: "Soft Edges",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "preset: text, optional, none to take the soft edges away: shape.soft_edges of the shapes selected, whose other keys these are; \
                 size: number, optional, in points on the paper, from 0 (none) to 100",
    },
    UiCommand {
        id: "format.bevel",
        label: "Bevel",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "top: text, optional, none or a bevel's name: shape.bevel of the shapes selected, whose keys these are and which says what each takes; \
                 top_width: number, optional, in points; \
                 top_height: number, optional, in points; \
                 bottom: text, optional, as top, for the bottom bevel; \
                 bottom_width: number, optional, in points; \
                 bottom_height: number, optional, in points; \
                 depth_colour: text, optional, the colour of the sides as #RRGGBB; \
                 depth_size: number, optional, in points; \
                 contour_colour: text, optional, the colour of the outline as #RRGGBB; \
                 contour_size: number, optional, in points; \
                 material: text, optional, a material's name; \
                 lighting: text, optional, a lighting's name; \
                 lighting_angle: number, optional, in degrees; \
                 reset: boolean, optional, true to set 3-D Format back first",
    },
    UiCommand {
        id: "format.rotation3d",
        label: "3-D Rotation",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "preset: text, optional, none to take the 3-D rotation away: shape.rotation_3d of the shapes selected, whose other keys these are; \
                 x: number, optional, the turn about the vertical axis in degrees; \
                 y: number, optional, the turn about the horizontal axis in degrees; \
                 z: number, optional, the turn about the view axis in degrees; \
                 perspective: number, optional, the field of view in degrees from 0 to 120; \
                 keep_text_flat: boolean, optional, true to leave the text out of the turn; \
                 distance_from_ground: number, optional, in points; \
                 reset: boolean, optional, true to set 3-D Rotation back first",
    },
    UiCommand {
        id: "format.backgroundColor",
        label: "Background Color",
        menu: &["Design", "Backgrounds"],
        shortcut: None,
        params: "background_color: text, the colour of the ground of the background design the page on view shows, as #RRGGBB, a colour of the theme of the page the design is drawn on as \
                 theme:accent1 (with a shade as theme:accent1:40), or default for the design's own ink: Design, Backgrounds, Background Color sends it as page.design_background_color \
                 for the page on view",
    },
    UiCommand {
        id: "format.paper",
        label: "Add Paper",
        menu: &["Design", "Hand-Drawn"],
        shortcut: None,
        params: "on: true or false, optional: true puts the Sketch Paper design behind the page on view as page.design_background does, false takes it off, and without it the page turns \
                 the other way from how it is: the row that reads Add Paper or Remove Paper sends no parameter",
    },
    UiCommand {
        id: "format.quickStyle",
        label: "Quick Styles",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "row: whole number, optional, from 1 to 6: the row of the Theme Styles in the gallery, with column; \
                 column: whole number, optional, from 1 to 7: the column of the Theme Styles, with row; \
                 variant: whole number, optional, from 0 to 3: one of the four Variant Styles instead",
    },
    UiCommand {
        id: "format.allowThemes",
        label: "Allow Themes",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "allow: true or false, optional: shape.allow_themes of the shapes selected on the page on view, false clearing Allow Themes (the shapes keep the theme they show and a later theme leaves \
                 them) and true ticking it again. Left out, the check item's press: the other way from how the box reads now",
    },
    UiCommand { id: "format.removeTheme", label: "Remove Theme", menu: &["Home", "Shape Styles"], shortcut: None, params: "none" },
    UiCommand {
        id: "format.options",
        label: "Format Options",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "tab: text, optional, Fill & Line (the default), Effects or Alt Text (Size & Properties opens it too): the Format Shape pane opens on it for the shapes selected (Fill Options, Line Options and More Arrows are this); \
                 section: text, optional, a section of the Effects tab to expand: Shadow, Reflection, Glow, Soft Edges, 3-D Format or 3-D Rotation (the tab is Effects when none is named, and the options items of the six sub-menus of the Effects menu are this)",
    },
    UiCommand {
        id: "format.painter",
        label: "Format Painter",
        menu: &["Home", "Clipboard"],
        shortcut: Some("Cmd+Shift+P"),
        params: "on: true to pick up the formatting of the shape selected (with two shapes selected or more, the first is the one copied and the others are painted at once), false to put the painter down, and without it the painter is toggled; \
                 keep: true to keep the painter on after it paints, until Escape (a double click on the button); \
                 to: array of whole numbers, optional, the shapes of the page shown to paint with what the painter holds, as a click on each would (the painter must be on)",
    },
    UiCommand {
        id: "format.text",
        label: "Format Selected Text",
        menu: &["Home", "Font"],
        shortcut: None,
        params: "font: text, optional, the name of the face (with nothing selected, every key sets what the next shapes drawn take, as document.next_format does, one undo step); \
                 size: number, optional, the size in points; \
                 bold: boolean, optional; \
                 italic: boolean, optional; \
                 underline: boolean, optional; \
                 strike: boolean, optional; \
                 color: text, optional, the colour of the text as #RRGGBB; \
                 align: text, optional, left, center, right, justify or distributed; \
                 valign: text, optional, top, middle or bottom; \
                 bullet: whole number, optional, 0 for no bullet and 1 to 7 for the marks of the table; \
                 indent: text, optional, increase or decrease, a quarter inch to the next multiple; \
                 case: text, optional, normal, all_caps, initial_caps or small_caps; \
                 direction: text, optional, ltr or rtl, the reading direction of the paragraphs; \
                 vertical: boolean, optional, true to run the text down the block and false across; \
                 position: text, optional, normal, superscript or subscript; \
                 language: text, optional, a language tag such as en-US; \
                 transparency: number, optional, from 0 to 100 percent; \
                 scale: number, optional, the width of the characters from 1 to 600 percent; \
                 spacing: number, optional, the space between letters in points, from -1584 (condensed) to 1584 (expanded); \
                 ind_left: number, optional, the indent before the text in inches on the paper; \
                 ind_right: number, optional, the indent after the text in inches on the paper; \
                 ind_first: number, optional, the indent of the first line in inches on the paper, negative to hang; \
                 space_before: number, optional, the space before a paragraph in points; \
                 space_after: number, optional, the space after a paragraph in points; \
                 line_spacing: number, optional, the space between lines as a percentage of the size, not with line_height; \
                 line_height: number, optional, an exact space between lines in points; \
                 bullet_chars: text, optional, the characters of a custom bullet; \
                 bullet_size: number, optional, the size of the bullet as a percentage, not with bullet_points; \
                 bullet_points: number, optional, the size of the bullet in points; \
                 text_position: number, optional, where the text after a bullet starts in inches on the paper; \
                 tabs: array, optional, the tab stops of the whole text as objects of position (inches) and alignment (left, center, right or decimal); \
                 tabs_add: array, optional, not with tabs, stops each shape gains beside its own, as objects as tabs takes them; \
                 tabs_slots: object, optional, not with tabs or tabs_add, the dialog's change of its stop list: from, the stops it opened with, and to, the stops at OK, each as tabs takes it, and each shape takes to's stop in each slot that changed and keeps its own in the others; \
                 default_tab: number, optional, the distance between the default tab stops in inches on the paper; \
                 margin_left: number, optional, the left margin of the text block in points; \
                 margin_right: number, optional, the right margin in points; \
                 margin_top: number, optional, the top margin in points; \
                 margin_bottom: number, optional, the bottom margin in points; \
                 label: text, optional, the name of the undo step (the Text dialog's OK sends Character Properties)",
    },
    UiCommand {
        id: "format.toggle",
        label: "Bold, Italic, Underline, Strikethrough, Bullets, Vertical Text, Caps",
        menu: &["Home", "Font"],
        shortcut: None,
        params: "what: text, bold, italic, underline, strike, bullets, vertical, all_caps or small_caps: it is turned off when every shape selected has it and on otherwise (bullets is the first bullet or none, and the two caps are their case or normal), and with nothing selected it is turned off when the next shape drawn has it and on otherwise, for the next shapes",
    },
    UiCommand {
        id: "format.size",
        label: "Increase or Decrease Font Size",
        menu: &["Home", "Font"],
        shortcut: None,
        params: "step: text, up or down: the next size of the list above or below the size of the shape selected first, or with nothing selected of the next shape drawn, for the next shapes",
    },
    UiCommand {
        id: "arrange.rotate",
        label: "Rotate Selected Shapes",
        menu: &["Home", "Arrange", "Position"],
        shortcut: None,
        params: "by: number, degrees counterclockwise: 90 is Rotate Left and -90 is Rotate Right",
    },
    UiCommand {
        id: "arrange.flip",
        label: "Flip Selected Shapes",
        menu: &["Home", "Arrange", "Position"],
        shortcut: None,
        params: "axis: text, horizontal (left to right) or vertical (top to bottom)",
    },
    UiCommand { id: "arrange.reverseEnds", label: "Reverse Ends of Selected Connectors", menu: &["Home", "Tools"], shortcut: None, params: "none" },
    UiCommand {
        id: "arrange.order",
        label: "Change the Drawing Order of Selected Shapes",
        menu: &["Home", "Arrange"],
        shortcut: None,
        params: "to: text, front, back, forward or backward",
    },
    UiCommand {
        id: "arrange.align",
        label: "Align Selected Shapes",
        menu: &["Home", "Arrange"],
        shortcut: None,
        params: "how: text, left, center, right, top, middle or bottom: the shapes selected after the first move to the first",
    },
    UiCommand {
        id: "clipboard.copy",
        label: "Copy",
        menu: &["Home", "Clipboard"],
        shortcut: None,
        params: "none: with characters selected in an open text box, those characters as its Ctrl+C copies them, else the shapes selected, or the page on view when nothing is selected",
    },
    UiCommand {
        id: "clipboard.copyDrawio",
        label: diacraft_engine::cmd::COPY_DRAWIO_LABEL,
        menu: &["Home", "Clipboard"],
        shortcut: None,
        params: "none: `edit.copy_drawio` of the selection, or of the page on view when nothing is selected, and its text put on the system clipboard as text alone",
    },
    UiCommand {
        id: "clipboard.cut",
        label: "Cut",
        menu: &["Home", "Clipboard"],
        shortcut: None,
        params: "none: with characters selected in an open text box, those characters as its Ctrl+X cuts them, else the shapes selected",
    },
    UiCommand {
        id: "clipboard.paste",
        label: "Paste",
        menu: &["Home", "Clipboard"],
        shortcut: None,
        params: "x: number, optional, the paper inch of the page where the middle of the copies goes; y: number, optional, the same up the page (give both or neither: with neither the copies land a step of 3% of the page width right and down, or, after a click of the person on empty paper with nothing selected, at the click)",
    },
    UiCommand {
        id: "window.pasteSpecial",
        label: "Paste Special",
        menu: &["Home", "Clipboard", "Paste"],
        shortcut: Some("Cmd+Alt+V"),
        params: "format: text, optional, one of shapes, svg, emf, wmf, png, bitmap, bmp, tiff, jpeg, html, rtf, text or files: that format alone is read from the system clipboard and \
                 pasted as one undo step with no dialog (with the dialog open it is the dialog's OK); x: number, optional, the paper inch of the page where the paste goes; \
                 y: number, optional, the same up the page (give both or neither); close: true to close the dialog and paste nothing. Without format and close it opens the \
                 Paste Special dialog, which lists the formats the system clipboard holds that DiaCraft reads",
    },
    UiCommand {
        id: "window.pasteAsHyperlink",
        label: "Paste as Hyperlink",
        menu: &["Home", "Clipboard", "Paste"],
        shortcut: None,
        params: "x: number, optional, the paper inch of the page where the middle of the new shape goes; y: number, optional, the same up the page (give both or \
                 neither: with neither it goes where a pasted text goes). Reads the system clipboard: DiaCraft shapes copied from a saved drawing become a new text \
                 shape showing the drawing's file name with one hyperlink to that file, and plain text that is one web, FTP, mail or file address becomes a new \
                 text shape showing it with one hyperlink to it, as one undo step (edit.paste_hyperlink), the new shape selected. Anything else is refused in words",
    },
    UiCommand {
        id: "clipboard.duplicate",
        label: "Duplicate",
        menu: &["Home", "Clipboard"],
        shortcut: None,
        params: "dx: number, optional, inches to the right of the originals, 0.25 by default; dy: number, optional, inches up from the originals, -0.25 by default",
    },
    UiCommand {
        id: "arrange.changeShape",
        label: "Change Shape",
        menu: &["Home", "Editing"],
        shortcut: None,
        params: "master: text, the id or the name of the master the selected shapes are changed to (`shape.change`); stencil: text, optional, the id of the stencil it is in (the built-in stencils are searched when it is left out)",
    },
    UiCommand { id: "arrange.group", label: "Group", menu: &["Home", "Arrange", "Group"], shortcut: None, params: "none" },
    UiCommand { id: "arrange.ungroup", label: "Ungroup", menu: &["Home", "Arrange", "Group"], shortcut: None, params: "none" },
    UiCommand {
        id: "arrange.convert_to_group",
        label: "Convert to Group",
        menu: &["Home", "Arrange", "Group"],
        shortcut: None,
        params: "break_master: true or false, optional (default false), true converts a shape made from a master and breaks its link to it, and without it a person is asked first while a program is refused in words",
    },
    UiCommand { id: "arrange.add_to_group", label: "Add to Group", menu: &["Home", "Arrange", "Group"], shortcut: None, params: "none" },
    UiCommand { id: "arrange.remove_from_group", label: "Remove from Group", menu: &["Home", "Arrange", "Group"], shortcut: None, params: "none" },
    UiCommand {
        id: "operations.union",
        label: "Union the Selected Shapes",
        menu: &["Developer", "Shape Design", "Operations"],
        shortcut: None,
        params: "none",
    },
    UiCommand {
        id: "operations.combine",
        label: "Combine the Selected Shapes",
        menu: &["Developer", "Shape Design", "Operations"],
        shortcut: None,
        params: "none",
    },
    UiCommand {
        id: "operations.fragment",
        label: "Fragment the Selected Shapes",
        menu: &["Developer", "Shape Design", "Operations"],
        shortcut: None,
        params: "none",
    },
    UiCommand {
        id: "operations.intersect",
        label: "Intersect the Selected Shapes",
        menu: &["Developer", "Shape Design", "Operations"],
        shortcut: None,
        params: "none",
    },
    UiCommand {
        id: "operations.subtract",
        label: "Subtract the Selected Shapes",
        menu: &["Developer", "Shape Design", "Operations"],
        shortcut: None,
        params: "none",
    },
    UiCommand {
        id: "operations.join",
        label: "Join the Selected Shapes",
        menu: &["Developer", "Shape Design", "Operations"],
        shortcut: None,
        params: "none",
    },
    UiCommand {
        id: "operations.trim",
        label: "Trim the Selected Shapes",
        menu: &["Developer", "Shape Design", "Operations"],
        shortcut: None,
        params: "none",
    },
    UiCommand {
        id: "operations.offset",
        label: "Offset the Selected Shapes",
        menu: &["Developer", "Shape Design", "Operations"],
        shortcut: None,
        params: "distance: number above 0, at least 0.0001, in the cells' own units like the engine's (`shape.offset`): for each path of each shape selected two new shapes, one on each side, \
                 and the originals stay",
    },
    UiCommand {
        id: "operations.offsetDialog",
        label: "Offset",
        menu: &["Developer", "Shape Design", "Operations"],
        shortcut: None,
        params: "close: true to close the Offset dialog without changing anything, and without it the dialog opens on the distance of 0.25 inch (6 mm on a metric page) (OK runs `operations.offset` \
                 with the distance typed in the page's measurement unit, and Cancel changes nothing)",
    },
    UiCommand {
        id: "operations.fitCurve",
        label: "Fit Curve the Selected Shapes",
        menu: &["Draw", "Shape Operations", "Operations"],
        shortcut: None,
        params: "tolerance: number of 0 or more, in the cells' own units like the engine's (`shape.fit_curve`); flags: whole number, optional, 0 or a sum of 1 (periodic splines), 2 (circular arcs) and \
                 4 (break at abrupt changes): each shape selected stays the same shape and its paths are made of fewer segments within the tolerance",
    },
    UiCommand {
        id: "operations.fitCurveDialog",
        label: "Fit Curve",
        menu: &["Draw", "Shape Operations", "Operations"],
        shortcut: None,
        params: "close: true to close the Fit Curve dialog without changing anything, and without it the dialog opens on a tolerance of a hundredth of an inch (a quarter of a millimetre on a metric page) \
                 with no box ticked (OK runs `operations.fitCurve` with the tolerance typed in the page's measurement unit and the flags the boxes say, and Cancel changes nothing)",
    },
    UiCommand {
        id: "window.options",
        label: "Options",
        menu: &["File"],
        shortcut: None,
        params: "tab: text, General, Customize Ribbon or Advanced: the Options dialog opens on it with the choice of ScreenTip style and the box Collapse the Search box by default, the Developer tab's box, the box Select shapes partially within area, the box Minimum distance between doubled \
                 connection points, the boxes Show Shapes window ScreenTips, Show other ScreenTips and Show shortcut keys in ScreenTips, the box Show New screen on launch and the box Run in developer mode as the window has them (OK sends `window.screentipStyle`, `window.collapseSearch`, `window.developer`, `window.selectPartially`, `window.connectionMinGap`, `window.shapesTips`, `window.otherTips`, `window.tipKeys`, `window.newScreenOnLaunch` and `window.developerMode` for what was changed); \
                 close: true to close the dialog without changing anything",
    },
    UiCommand {
        id: "app.about",
        label: "About DiaCraft",
        menu: &["File"],
        shortcut: None,
        params: "close: true to close the panel at once, and without it the panel opens (the octopus cover over the whole popup, with the version, the git release, the year and the licence with a link to \
                 each of its two pages, and a link to the third-party licences, which runs `app.licenses`): it has no timer, and goes on a click outside the links or on Escape, as the splash at the start does",
    },
    UiCommand {
        id: "app.licenses",
        label: "Third-Party Licences",
        menu: &["File"],
        shortcut: None,
        params: "close: true to close the window at once, and without it the window opens (it shows THIRD-PARTY-LICENSES.txt, the libraries DiaCraft is built from and the licences they are under, in a \
                 list that scrolls with the wheel, the bar, Page Up, Page Down, Home, End and the arrow keys, needs no drawing and goes on Escape or its Close button)",
    },
    UiCommand {
        id: "app.feedback",
        label: "Feedback",
        menu: &["Help"],
        shortcut: None,
        params: "open: true or false, optional (default true). It makes the address of a new issue on DiaCraft's public repository, with the version, the system and the language filled in and a heading \
                 for the person's words, opens it in the browser and answers url and opened. DiaCraft sends nothing: the person reads and edits the page. With false it answers the address and opens nothing. \
                 A program's call opens nothing unless DiaCraft was started with --automation-open-links",
    },
    UiCommand { id: "app.ownWindow", label: "Open in Its Own Window", menu: &["File"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.fullScreen",
        label: "Full Screen",
        menu: &["View", "Views"],
        shortcut: None,
        params: "on: true or false, optional: true goes to full screen with the keyboard locked (a click is what lets the browser do it), false leaves it, and without it the window turns the other way from how it is",
    },
    UiCommand { id: "app.closeWindow", label: "Close Window", menu: &["File"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.presentation",
        label: "Presentation Mode",
        menu: &["View", "Views"],
        shortcut: Some("F5"),
        params: "on: true or false, optional, true shows the drawing's pages one at a time in full screen with nothing but the page (starting on the page on view, or on the first page that is not a background when a background page is on view), false ends it and gives back the window as it was, and without it the mode turns the other way from how it is",
    },
];

/// The window command with this id.
pub fn find_ui_command(id: &str) -> Option<&'static UiCommand> {
    UI_COMMANDS.iter().find(|c| c.id == id)
}

/// Whether `id` names a command in either registry.
pub fn known(id: &str) -> bool {
    find_command(id).is_some() || find_ui_command(id).is_some()
}

/// Whether an Undo of the step the command `id` makes opens again the text editor the command closed (`edit/reopen.rs`): Duplicate, as the reference application
/// does. Another command that ends a text edit and makes one step can join here.
pub(crate) fn reopens_editor_on_undo(id: &str) -> bool {
    id == "clipboard.duplicate"
}

/// Whether running the command `id` first ends a text edit that is open and sends what was typed (of the M3 review): every engine
/// command that changes something (a query does not: a program that polls `document.inspect` must not close a person's text box), and the
/// window's commands that change the page or the shapes selected, or leave the drawing area for the File view. Zoom, panels, the theme and
/// the tool leave the box open, and so do Copy and Cut while a box is open ([`DiacraftApp::acts_on_the_box_text`]).
pub(crate) fn ends_text_edit(id: &str) -> bool {
    match find_command(id) {
        Some(spec) => spec.journal,
        // `format.*` send what was typed themselves, because they need the characters selected in the box before it closes (`format.rs`).
        None => matches!(
            id,
            "page.select"
                | "window.insertPage"
                | "edit.select"
                | "edit.selectAll"
                | "window.editText"
                | "edit.selectByType"
                | "edit.selectRegion"
                | "window.selectByType"
                | "window.protection"
                | "window.themeColors"
                | "window.dataGraphicItem"
                | "window.newDataGraphic"
                | "window.editDataGraphic"
                | "window.insertPicture"
                | "window.callout"
                | "window.calloutFields"
                | "window.relayout"
                | "window.autoSpace"
                | "arrange.moveOffPageBreaks"
                | "arrange.avoidPageBreaks"
                | "arrange.rotate_diagram"
                | "window.followLink"
                | "window.presentation"
                | "window.backstage"
                | "window.customProperties"
                | "window.openView"
                | "window.pageSetup"
                | "window.altText"
                | "window.linkData"
                | "window.linkRow"
                | "window.unlinkFromRow"
                | "window.showFinding"
                | "window.checkDiagram"
                | "window.showIssue"
                | "window.ignoreIssue"
                | "window.showIgnoredIssues"
                | "window.reorderPages"
                | "window.snapGlue"
                | "window.layerProperties"
                | "window.assignLayer"
                | "window.defineShapeData"
                | "window.addShapeDataSet"
                | "window.deleteShapeDataSet"
                | "window.deleteDataGraphic"
                | "window.renameDataGraphic"
                | "window.askShapeData"
                | "window.columnSettings"
                | "window.showLinkedShapes"
                | "window.renameDataSet"
                | "window.sourceProperties"
                | "window.dataGraphicPosition"
                | "window.dataGraphicConfigure"
                | "window.containerAdd"
                | "window.containerDo"
                | "window.connectionPointsDo"
                | "window.swimlaneDo"
                | "window.orgChartDo"
                | "window.zoomDialog"
                | "window.rulerGrid"
                | "window.find"
                | "window.quickImport"
                | "window.dataSelector"
                | "format.rotateText"
                | "format.painter"
                | "window.tab"
                | "arrange.rotate"
                | "arrange.flip"
                | "arrange.reverseEnds"
                | "arrange.order"
                | "arrange.align"
                | "arrange.changeShape"
                | "arrange.group"
                | "arrange.ungroup"
                | "arrange.convert_to_group"
                | "arrange.add_to_group"
                | "arrange.remove_from_group"
                | "clipboard.copy"
                | "clipboard.copyDrawio"
                | "clipboard.cut"
                | "clipboard.paste"
                | "window.pasteSpecial"
                | "window.pasteAsHyperlink"
                | "clipboard.duplicate"
                | "operations.union"
                | "operations.combine"
                | "operations.fragment"
                | "operations.intersect"
                | "operations.subtract"
                | "operations.join"
                | "operations.trim"
                | "operations.offset"
                | "operations.fitCurve"
        ),
    }
}

fn bad(cmd: &str, msg: impl Into<String>) -> EngineError {
    EngineError::BadParams { cmd: cmd.to_owned(), msg: msg.into() }
}

fn number(cmd: &str, p: &Map<String, Value>, key: &str) -> Result<Option<f64>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v.as_f64().filter(|n| n.is_finite()).map(Some).ok_or_else(|| bad(cmd, format!("`{key}` must be a finite number"))),
    }
}

fn flag(cmd: &str, p: &Map<String, Value>, key: &str) -> Result<Option<bool>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(b)) => Ok(Some(*b)),
        Some(_) => Err(bad(cmd, format!("`{key}` must be true or false"))),
    }
}

/// A whole number, of either sign, that may be left out.
fn signed(cmd: &str, p: &Map<String, Value>, key: &str) -> Result<Option<i64>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v.as_i64().map(Some).ok_or_else(|| bad(cmd, format!("`{key}` must be a whole number"))),
    }
}

fn text<'a>(cmd: &str, p: &'a Map<String, Value>, key: &str) -> Result<&'a str> {
    match p.get(key) {
        Some(Value::String(s)) => Ok(s),
        Some(_) => Err(bad(cmd, format!("`{key}` must be text"))),
        None => Err(bad(cmd, format!("missing `{key}`"))),
    }
}

/// A whole number that may be left out.
fn optional_whole(cmd: &str, p: &Map<String, Value>, key: &str) -> Result<Option<u32>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v.as_u64().and_then(|n| u32::try_from(n).ok()).map(Some).ok_or_else(|| bad(cmd, format!("`{key}` must be a whole number"))),
    }
}

/// The most row ids `window.externalDataSelect` takes in one list.
const MAX_SELECTED_ROWS: usize = 100_000;

/// A list of at most `most` whole numbers that may be left out.
fn optional_wholes(cmd: &str, p: &Map<String, Value>, key: &str, most: usize) -> Result<Option<Vec<u32>>> {
    let wrong = || bad(cmd, format!("`{key}` must be a list of whole numbers"));
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Array(items)) if items.len() <= most => {
            items.iter().map(|v| v.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(wrong)).collect::<Result<Vec<u32>>>().map(Some)
        }
        Some(Value::Array(_)) => Err(bad(cmd, format!("`{key}` holds at most {most} numbers"))),
        Some(_) => Err(wrong()),
    }
}

fn optional_text<'a>(cmd: &str, p: &'a Map<String, Value>, key: &str) -> Result<Option<&'a str>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(s)),
        Some(_) => Err(bad(cmd, format!("`{key}` must be text"))),
    }
}

/// The rectangle the zoom and fit commands work in before the window has drawn a frame to say how big the drawing area is.
fn fallback_area() -> egui::Rect {
    egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000.0, 600.0))
}

impl DiacraftApp {
    /// Runs the window command `id` if there is one. `None`: it is not a window command, so the engine has it.
    pub(crate) fn run_window_command(&mut self, id: &str, params: &Value) -> Option<Result<Value>> {
        let spec = find_ui_command(id)?;
        Some(self.run_ui_spec(spec, params))
    }

    fn run_ui_spec(&mut self, spec: &UiCommand, params: &Value) -> Result<Value> {
        let map = match params {
            Value::Null => Map::new(),
            Value::Object(m) => m.clone(),
            _ => return Err(bad(spec.id, "parameters must be a JSON object")),
        };
        let keys = param_keys(spec.params).map_err(|e| EngineError::Internal { cmd: spec.id.to_owned(), msg: e })?;
        if let Some(unknown) = map.keys().find(|k| !keys.contains(&k.as_str())) {
            let known =
                if keys.is_empty() { "the command takes no parameters".to_owned() } else { format!("the command takes: {}", keys.join(", ")) };
            return Err(bad(spec.id, format!("unknown parameter `{}`; {known}", shown(unknown, 64))));
        }
        // A dialog can always be closed.
        let closing = matches!(map.get("close"), Some(Value::Bool(true)))
            && matches!(
                spec.id,
                "window.templateDetail"
                    | "window.sampleDetail"
                    | "window.textDialog"
                    | "window.pageSetup"
                    | "window.headerFooter"
                    | "window.reorderPages"
                    | "window.snapGlue"
                    | "window.layerProperties"
                    | "window.customProperties"
                    | "window.assignLayer"
                    | "window.defineShapeData"
                    | "window.addShapeDataSet"
                    | "window.deleteShapeDataSet"
                    | "window.deleteDataGraphic"
                    | "window.renameDataGraphic"
                    | "window.askShapeData"
                    | "window.linkData"
                    | "window.linkRow"
                    | "window.refreshData"
                    | "window.configureRefresh"
                    | "window.selectMatchingRow"
                    | "window.columnSettings"
                    | "window.renameDataSet"
                    | "window.sourceProperties"
                    | "window.options"
                    | "window.zoomDialog"
                    | "window.shapeReports"
                    | "window.compareDrawings"
                    | "window.quickImport"
                    | "window.dataSelector"
                    | "window.pasteSpecial"
                    | "window.rulerGrid"
                    | "operations.offsetDialog"
                    | "operations.fitCurveDialog"
                    | "window.colorsDialog"
                    | "window.themeColors"
                    | "window.dataGraphicItem"
                    | "window.newDataGraphic"
                    | "window.editDataGraphic"
                    | "window.relayoutOptions"
                    | "window.spacingOptions"
                    | "window.find"
                    | "window.hyperlinks"
                    | "window.screenTip"
                    | "window.field"
                    | "window.symbols"
                    | "window.sheetInsertSection"
                    | "window.sheetEditFormula"
                    | "window.protection"
                    | "window.help"
                    | "window.search"
                    | "app.about"
                    | "app.licenses"
            );
        // Define Shape Data that names a set asks nothing of the shapes selected.
        let names_set = spec.id == "window.defineShapeData" && map.get("set").is_some_and(|v| !v.is_null());
        // Edit Text and Show Linked Row that name a shape are asked about that shape, not about the selection: the menu's row names the shape right-clicked among several selected.
        let names_shape = matches!(spec.id, "window.editText" | "window.showLinkedRow") && map.get("id").is_some_and(|v| !v.is_null());
        // Copy that names a master is not asked for a selection: the menu's row names the tile right-clicked outside it.
        let names_master = spec.id == "shapes.copy" && map.get("master").is_some_and(|v| !v.is_null());
        // Link to Selected Shapes that names its shapes asks nothing of the selection.
        let names_shapes = spec.id == "window.linkRow" && map.get("shapes").is_some_and(|v| !v.is_null());
        // Edit Data Graphic that names a data graphic (the gallery's tile menu, Edit...) asks nothing of the selection: the dialog says what it cannot open on.
        let names_graphic = spec.id == "window.editDataGraphic" && map.get("name").is_some_and(|v| !v.is_null());
        // Edit Theme Colors changes a set and asks nothing of the page on view (a page with no theme keeps it unused): the dialog says what it cannot open.
        let edits_set = spec.id == "window.themeColors" && map.get("edit").is_some_and(|v| !v.is_null());
        // Copy and Cut while a text box is open belong to the box: it copies or cuts the characters selected in it, and refuses in words while it holds a caret.
        let of_the_text_box = matches!(spec.id, "clipboard.copy" | "clipboard.cut") && self.ui.edit.editing_text();
        // The Org Chart tab's family is chosen on a page with no position too: it is asked about as `orgchart.change_family` is, not as the chart's commands are.
        let family = spec.id == "window.orgChartDo" && map.get("op").and_then(Value::as_str) == Some("family");
        if family {
            self.command_enabled("orgchart.change_family").map_err(|reason| EngineError::Disabled { cmd: spec.id.to_owned(), reason })?;
        } else if !closing && !names_shape && !names_shapes && !names_set && !names_master && !edits_set && !names_graphic && !of_the_text_box {
            self.window_command_enabled(spec.id).map_err(|reason| EngineError::Disabled { cmd: spec.id.to_owned(), reason })?;
        }
        self.apply_window_command(spec.id, &map)
    }

    /// Whether Group can run now (Group renders live for one rectangle, two rectangles and one member, and greyed for a whole group): a
    /// drawing is open and the shapes selected are in one list. One shape alone is grouped too, unless it is a group; a member alone is taken out of its
    /// group into a new one.
    fn group_enabled(&self) -> std::result::Result<(), String> {
        if self.session().document().is_none() {
            return Err("no document open".to_owned());
        }
        match self.ui.edit.selection() {
            [] => Err("nothing is selected".to_owned()),
            [only] => self.group_alone_refusal(*only).map_or(Ok(()), |why| Err(why.to_owned())),
            _ if !self.selection_in_one_list() => Err("the shapes are in different groups: a group is made of shapes in one list".to_owned()),
            _ => Ok(()),
        }
    }

    /// Whether Convert to Group can run now (live for one rectangle, two rectangles and one member, and greyed for a whole group): a drawing
    /// is open and shapes are selected, and not a group alone. What the command does not convert it refuses in its words.
    fn convert_to_group_enabled(&self) -> std::result::Result<(), String> {
        if self.session().document().is_none() {
            Err("no document open".to_owned())
        } else if self.ui.edit.selection().is_empty() {
            Err("nothing is selected".to_owned())
        } else if let [only] = self.ui.edit.selection()
            && self.group_alone_refusal(*only).is_some()
        {
            Err("a group is not converted to a group: select an SVG picture or a plain shape".to_owned())
        } else {
            Ok(())
        }
    }

    /// Add to Group wants a group selected with the shapes to put in it (the first selected, when several groups are), and Remove from Group a member selected (a second click on a shape of a selected group).
    fn group_members_enabled(&self, id: &str) -> std::result::Result<(), String> {
        if self.session().document().is_none() {
            Err("no document open".to_owned())
        } else if self.ui.edit.selection().is_empty() {
            Err("nothing is selected".to_owned())
        } else if id == "arrange.add_to_group"
            && let Err(why) = self.selection_to_add_or_why()
        {
            Err(why.to_owned())
        } else if id == "arrange.remove_from_group" && self.selected_members().is_empty() {
            Err("no shape selected is a member of a group".to_owned())
        } else {
            Ok(())
        }
    }

    /// Whether Copy, Cut or Copy for draw.io (`id`) can run now. **While a text box is open, Copy and Cut act on the characters selected in it** and wait for
    /// some, and Copy for draw.io leaves the box alone. With no box, Copy with nothing selected takes the page on view, when it has a shape
    /// And Cut takes only what is selected.
    fn copy_enabled(&self, id: &str) -> std::result::Result<(), String> {
        if self.session().document().is_none() {
            Err("no document open".to_owned())
        } else if self.ui.edit.editing_text() {
            if id == "clipboard.copyDrawio" {
                Err("a text box is open: its text is copied and cut by its own keys".to_owned())
            } else if self.text_selected_in_the_box() {
                Ok(())
            } else {
                Err("no text is selected in the open text box".to_owned())
            }
        } else if self.ui.edit.selection().is_empty() && !(id != "clipboard.cut" && self.page_has_shapes()) {
            Err("nothing is selected".to_owned())
        } else {
            Ok(())
        }
    }

    /// Whether the command `id` belongs to the open text box — Copy and Cut, which copy or cut the characters selected in it, or refuse in words
    /// while it holds a caret — and so leaves the box open.
    pub(crate) fn acts_on_the_box_text(&self, id: &str) -> bool {
        matches!(id, "clipboard.copy" | "clipboard.cut") && self.ui.edit.editing_text()
    }

    /// Whether the window command `id` can run now, and if not why.
    pub(crate) fn window_command_enabled(&self, id: &str) -> std::result::Result<(), String> {
        // The shape operations ask the engine, once for each drawing, revision, page and selection (`operations.rs`).
        if let Some(op) = crate::operations::op_of_enabled_command(id) {
            return self.shape_op_verdict(op);
        }
        match id {
            "shapes.insertSelected" => self.insert_selected_enabled(),
            "shapes.moreResults" => self.more_results_enabled(),
            "window.ignoreIssue" => self.ignore_issue_verdict(""),
            "window.showIgnoredIssues" => self.show_ignored_verdict(),
            "shapes.copy" => self.copy_masters_enabled(),
            "view.zoomIn"
            | "view.zoomOut"
            | "view.zoom"
            | "view.fitPage"
            | "view.fitWidth"
            | "window.zoomDialog"
            | "window.shapeReports"
            | "window.compareDrawings"
            // Quick Import and the Data Selector end in `data.import`, which needs a drawing and nothing else.
            | "window.quickImport"
            | "window.dataSelector"
            | "window.find"
            | "view.pan"
            | "page.select"
            | "window.pane"
            | "window.externalData"
            | "window.paneDock"
            | "window.paneTab"
            | "window.paneMove"
            | "window.explorerBranch"
            | "window.newComment"
            | "window.showComment"
            | "window.stepComment"
            | "window.altText"
            | "window.showFinding"
            | "window.checkDiagram"
            | "window.showIssue"
            | "tool.pointer"
            | "tool.connector"
            | "tool.text"
            | "tool.vertical_text"
            | "tool.text_block"
            | "tool.rectangle"
            | "tool.ellipse"
            | "tool.line"
            | "tool.freeform"
            | "tool.arc"
            | "tool.pencil"
            | "tool.area_select"
            | "tool.lasso_select"
            | "window.selectByType"
            | "edit.selectByType"
            | "edit.selectRegion"
            | "window.selectPartially"
            | "window.freeformSmoothing"
            | "window.pageSetup"
            // Any page can be copied as a picture: it needs a drawing and nothing else, as the page is the argument.
            | "window.copyPagePicture"
            | "edit.select"
            | "edit.selectAll"
            | "print.set"
            | "print.start"
            | "window.headerFooter"
            // The Font, Paragraph and Shape Styles controls act on the selection, and with nothing selected on what the next shapes drawn take.
            | "format.shape"
            | "format.text"
            | "format.toggle"
            | "format.size"
            // The Colors dialog opens on a drawing; what its target sends says whether it can, at its opening (a selection for a shape's colours, a ground for Background Color).
            | "window.colorsDialog"
            // Edit Item opens on a data graphic of the drawing, which the command names.
            | "window.dataGraphicItem" => {
                if self.session().document().is_none() {
                    Err("no document open".to_owned())
                } else {
                    Ok(())
                }
            }
            // Help works with no drawing open and with nothing selected.
            "window.help" | "window.contextHelp" | "window.masterHelp" => Ok(()),
            "window.search" => self.search_verdict(),
            "window.themeColors" => self.theme_colours_enabled(),
            // The key adds a page at the end from the page on view, so there must be one that is not a background.
            "window.insertPage" => self.insert_page_enabled(),
            // Remove Theme waits for a shape selected that has a theme it can lose.
            "format.removeTheme" => self.remove_theme_verdict(),
            // They act on the selection.
            "draw.closeShape"
            | "format.gradient"
            | "format.shadow"
            | "format.reflection"
            | "format.glow"
            | "format.softEdges"
            | "format.bevel"
            | "format.rotation3d"
            | "format.allowThemes"
            | "format.options"
            | "format.rotateText"
            | "window.textDialog"
            | "window.protection"
            | "arrange.rotate"
            | "arrange.flip"
            | "arrange.order" => {
                if self.session().document().is_none() {
                    Err("no document open".to_owned())
                } else if self.ui.edit.selection().is_empty() {
                    Err("nothing is selected".to_owned())
                } else {
                    Ok(())
                }
            }
            // Putting pages in order needs two pages, as `page.move` does, and the dialog puts the pages that are not backgrounds in order (a background has no place among
            // them), so it needs two of those.
            "window.reorderPages" => {
                self.command_enabled("page.move")?;
                let pages = self.session().document().map_or(0, |doc| doc.pages.iter().filter(|p| !p.background).count());
                if pages < 2 { Err("the drawing has one page that is not a background".to_owned()) } else { Ok(()) }
            }
            // Background Color paints the ground of the background design the page on view shows (provisional: `page_design_ui.rs`).
            "format.backgroundColor" => self.background_ground().map(|_| ()),
            // Add Paper and Remove Paper send `page.design_background`, which needs a document.
            "format.paper" => self.command_enabled("page.design_background"),
            // The dialog sends `snap.set`, which needs a document.
            "window.snapGlue" => self.command_enabled("snap.set"),
            // The Ruler & Grid dialog sends `page.ruler_grid`, which needs a document ("a drawing page is open").
            "window.rulerGrid" => self.command_enabled("page.ruler_grid"),
            // The ShapeSheet window: a sheet opens on a drawing, and the rest act on a sheet that is open (`sheet/mod.rs`).
            "window.shapesheet" => self.sheet_open_verdict("{}"),
            "window.sheetTab"
            | "window.sheetClose"
            | "window.sheetDock"
            | "window.sheetView"
            | "window.sheetSections"
            | "window.sheetCollapse"
            | "window.sheetSelect"
            | "window.sheetEdit" => self.sheet_acts_verdict(),
            // The rows, sections and Editing group: what the selection allows, as the ribbon's controls say it (`sheet/rows.rs`).
            "window.sheetInsertRow"
            | "window.sheetDeleteRow"
            | "window.sheetInsertSection"
            | "window.sheetDeleteSection"
            | "window.sheetEditFormula"
            | "window.sheetAddRow" => self.sheet_command_verdict(id),
            // The Insert tab: a picture needs a document, Link the one shape selected, Field and Symbol a text box that is open or the one shape selected.
            "window.insertPicture" => self.command_enabled("insert.picture"),
            "window.callout" => self.callout_enabled(),
            "window.calloutFields" => self.command_enabled("callout.fields"),
            // Re-Layout Page, Auto Space and the Position menu's items work on a drawing with shapes ("Auto Space ... work on the selected
            // shapes, or on every shape when nothing is selected"), so the menu is quiet in an empty drawing.
            "window.relayout"
            | "window.relayoutOptions"
            | "window.autoSpace"
            | "arrange.moveOffPageBreaks"
            | "window.spacingOptions"
            | "arrange.avoidPageBreaks"
            | "arrange.rotate_diagram" => self.relayout_enabled(),
            "view.pageBreaks" => self.command_enabled("page_breaks.set"),
            // The detail of a template and the pane of a sample make the drawing with `file.new`.
            "window.templateDetail" | "window.sampleDetail" => self.command_enabled("file.new"),
            "window.hyperlinks" => self.links_enabled(),
            "window.screenTip" => self.screen_tip_enabled(),
            // Edit Text opens the text of the one shape selected, unless it is locked (`edit/text.rs`).
            "window.editText" => self.edit_text_verdict(None).map(|_| ()),
            "window.followLink" => self.command_enabled("hyperlink.follow"),
            "window.field" => self.field_enabled(),
            "window.symbols" | "window.symbol" => self.symbol_enabled(),
            // The layers' dialogs send `layer.*`, which need a document; Assign to Layer works on the shapes selected.
            "window.layerProperties" => self.command_enabled("layer.add"),
            // The Custom Properties dialog sends `document.set_properties`, which needs a document.
            "window.customProperties" => self.command_enabled("document.set_properties"),
            // The Shape Data dialog sends `shapedata.define` for the one shape selected.
            "window.defineShapeData" => self.define_data_enabled(),
            "window.dataField" => self.command_enabled("data_graphic.field"),
            "window.dataGraphicPosition" => self.data_position_verdict(),
            "window.dataGraphicConfigure" => self.data_configure_verdict(),
            "window.dataGraphicSelect" => self.command_enabled("data_graphic.list"),
            "window.deleteDataGraphic" => self.command_enabled("data_graphic.delete"),
            "window.renameDataGraphic" => self.command_enabled("data_graphic.rename"),
            "window.newDataGraphic" | "window.editDataGraphic" => self.data_graphic_edit_verdict(id),
            "window.addShapeDataSet" => self.command_enabled("shapedata.set_add"),
            "window.deleteShapeDataSet" => {
                self.command_enabled("shapedata.set_delete")?;
                let any = self.session.document().is_some_and(|doc| !doc.shape_data_sets.sets.is_empty());
                if any { Ok(()) } else { Err("the drawing has no shape data sets".to_owned()) }
            }
            "window.askShapeData" => self.command_enabled("shapedata.set"),
            // Link Data needs a data set, Link to Selected Shapes shapes too, and Unlink from Row a linked shape selected (`link_data_wizard.rs`).
            "window.linkData" => self.link_data_enabled(),
            // Refresh All and Refresh Data need a data set, Configure Refresh too, Autolink After Refresh a drawing, and Select Matching Row the engine's `data.resolve` (`refresh_data.rs`).
            "window.refreshAll" | "window.refreshData" => self.refresh_enabled(),
            "window.configureRefresh" => self.configure_refresh_enabled(),
            "window.autolinkAfterRefresh" => self.autolink_after_refresh_enabled(),
            "window.selectMatchingRow" => self.select_matching_row_enabled(),
            "window.linkRow" => self.link_row_enabled(),
            "window.unlinkFromRow" => self.unlink_row_enabled(),
            // Arrange by needs a data set with a tab in the External Data window, and Show Linked Row a shape linked to a row (`external_data/`).
            "window.externalDataArrange"
            | "window.showLinkedRow"
            | "window.columnSettings"
            | "window.externalDataSelect"
            | "window.showLinkedShapes"
            | "window.renameDataSet"
            | "window.sourceProperties" => self.external_data_row_verdict(id),
            "window.assignLayer" => {
                self.command_enabled("layer.assign")?;
                if self.ui.edit.selection().is_empty() { Err("nothing is selected".to_owned()) } else { Ok(()) }
            }
            // The containers: one is added anywhere there is a drawing; the rest act on the shapes selected (`container_ui.rs`).
            "window.containerAdd" => self.command_enabled("container.add"),
            // Doubling and halving connection points (`edit/conn_edges.rs`): a command with no action named can run when a doubling or a halving of every edge of the shapes selected can; the
            // controls and the keys ask with their action (`connection_verdict_for`).
            "window.connectionPointsDo" => self.connection_verdict_any(),
            // The swimlanes: the page on view has a structure of lanes (`swimlane_ui.rs`).
            "window.swimlaneDo" => {
                self.command_enabled("swimlane.info")?;
                if self.swimlane_present() { Ok(()) } else { Err("the page has no swimlanes".to_owned()) }
            }
            "window.containerDo" => {
                self.command_enabled("container.info")?;
                if self.ui.edit.selection().is_empty() { Err("nothing is selected".to_owned()) } else { Ok(()) }
            }
            // The Org Chart tab (`org_ui.rs`): where there is a chart.
            "window.orgChartDo" => self.command_enabled("orgchart.relayout"),
            // Change Style's check item: where the gallery is (a drawing open, a page with no position too).
            "window.orgChartAutoLayout" => self.command_enabled("orgchart.change_family"),
            // The box is the drawing's and the program's setting is over it: greyed out while that is off.
            // The browser version's own commands (`page_host.rs`): they need the page of a browser.
            "app.ownWindow" => self.own_window_enabled(),
            "window.fullScreen" => self.full_screen_enabled(),
            "app.closeWindow" => self.close_window_enabled(),
            // Presentation Mode (`presentation.rs`): with a drawing, and not from the File view or a dialog.
            "window.presentation" => self.presentation_enabled(),
            // The ribbon's KeyTips (`ribbon/keytips.rs`): where a key shows them, with no dialog or Presentation Mode over the window, and shown from nothing not over the File view.
            "window.keyTips" => self.keytips_enabled(),
            "window.macKeyTips" => self.mac_keytips_enabled(),
            "view.autoConnect" => {
                if !self.ui.enable_autoconnect {
                    Err("AutoConnect is turned off for the program (File, Options, Advanced, Enable AutoConnect)".to_owned())
                } else {
                    self.command_enabled("autoconnect.set")
                }
            }
            // Reverse Ends works on the connectors and lines among the shapes selected (`arrange.rs`).
            "arrange.reverseEnds" => self.reverse_ends_enabled(),
            "arrange.align" => {
                if self.session().document().is_none() {
                    Err("no document open".to_owned())
                } else if self.ui.edit.selection().len() < 2 {
                    Err("select two shapes or more: the others move to the first".to_owned())
                } else {
                    Ok(())
                }
            }
            // Change Shape works on the shapes selected, and the document may turn swapping off (`DocLockReplace`).
            "arrange.changeShape" => {
                if self.session().document().is_none() {
                    Err("no document open".to_owned())
                } else if self.ui.edit.selection().is_empty() {
                    Err("nothing is selected".to_owned())
                } else {
                    self.command_enabled("shape.change")
                }
            }
            "clipboard.duplicate" => {
                if self.session().document().is_none() {
                    Err("no document open".to_owned())
                } else if self.ui.edit.selection().is_empty() {
                    Err("nothing is selected".to_owned())
                } else {
                    Ok(())
                }
            }
            "clipboard.copy" | "clipboard.copyDrawio" | "clipboard.cut" => self.copy_enabled(id),
            "window.pasteSpecial" => self.paste_special_enabled(),
            "window.pasteAsHyperlink" => self.paste_hyperlink_enabled(),
            "clipboard.paste" => {
                if self.session().document().is_none() {
                    Err("no document open".to_owned())
                } else if self.ui.edit.editing_text() {
                    Err("a text box is open: its text is pasted by its own key".to_owned())
                } else if !self.pastes_from_the_system() && self.session().clipboard().is_none_or(|clip| clip.is_empty()) {
                    // Where the person's paste asks the system clipboard, what it holds is known only when it is asked.
                    Err("the clipboard is empty".to_owned())
                } else {
                    Ok(())
                }
            }
            "format.painter" => self.format_painter_enabled(),
            "format.quickStyle" => match self.quick_refusal() {
                Some(why) => Err(why),
                None if self.ui.edit.selection().is_empty() => Err("nothing is selected".to_owned()),
                None => Ok(()),
            },
            "arrange.group" => self.group_enabled(),
            "arrange.ungroup" => {
                if self.session().document().is_none() {
                    Err("no document open".to_owned())
                } else if self.ui.edit.selection().is_empty() {
                    Err("nothing is selected".to_owned())
                } else if !self.selection_has_group() {
                    Err("no shape selected is a group".to_owned())
                } else {
                    Ok(())
                }
            }
            "arrange.convert_to_group" => self.convert_to_group_enabled(),
            "arrange.add_to_group" | "arrange.remove_from_group" => self.group_members_enabled(id),
            // The Open page is the desktop's: in the browser version Ctrl+O is the page's chooser, which this command does not open (a program's call opens no dialog).
            "window.openView" => self.open_view_enabled(),
            // Recover Drawings lists the copies a start found: with none, it is greyed in the File view and refused here.
            #[cfg(not(target_arch = "wasm32"))]
            "window.recover" => self.recover_verdict(),
            _ => Ok(()),
        }
    }

    /// Whether the command `id`, the window's or the engine's, can run now, and if not why.
    pub fn command_enabled(&self, id: &str) -> std::result::Result<(), String> {
        if find_ui_command(id).is_some() {
            return self.window_command_enabled(id);
        }
        // A variant is a variant of the page's theme, which only the window knows the page of (`ribbon/design.rs`).
        if matches!(id, "theme.variant" | "theme.effects" | "theme.connectors" | "theme.embellishment")
            && let Some(why) = self.variant_refusal()
        {
            return Err(why);
        }
        match find_command(id) {
            // Delete acts on the selection, which only the window knows.
            Some(_) if id == "shape.delete" && self.ui.edit.selection().is_empty() && self.ui.edit.guides().is_empty() => {
                Err("nothing is selected".to_owned())
            }
            // Export from the window needs the app's Save dialog to name the file, as Open does, and one at a time.
            Some(_) if id == "file.export" && !self.export_dialog_available() => {
                Err(self.file_dialog_busy().unwrap_or_else(|| "there is no file dialog to name the picture with now".to_owned()))
            }
            Some(spec) => (spec.enabled)(self.session()),
            None => Err(format!("unknown command `{}`", shown(id, 64))),
        }
    }

    /// Whether `window.externalDataArrange`, `window.showLinkedRow`, `window.columnSettings`, `window.externalDataSelect`, `window.showLinkedShapes`, `window.renameDataSet` or
    /// `window.sourceProperties` can run.
    fn external_data_row_verdict(&self, id: &str) -> std::result::Result<(), String> {
        if id == "window.showLinkedRow" {
            self.linked_rows_of(None, None).map(drop)
        } else {
            self.external_data_front().map(|_| ()).ok_or_else(|| "the drawing holds no data set".to_owned())
        }
    }

    /// `window.externalDataArrange {column?, set?}`, `window.showLinkedRow {id?, page?, set?}`, `window.columnSettings {set?, close?}`, `window.externalDataSelect {set?, rows?, all?}`,
    /// `window.showLinkedShapes {set?, row?, shape?, page?}`, `window.renameDataSet {set?, close?}` and `window.sourceProperties {set?, close?}`.
    fn external_data_row_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<()> {
        match id {
            "window.showLinkedRow" => {
                self.show_linked_row(optional_whole(id, p, "id")?, optional_whole(id, p, "page")?, optional_whole(id, p, "set")?)
            }
            "window.externalDataSelect" => {
                self.external_data_select(optional_whole(id, p, "set")?, optional_wholes(id, p, "rows", MAX_SELECTED_ROWS)?, flag(id, p, "all")?)
            }
            "window.showLinkedShapes" => self.show_linked_shapes(
                optional_whole(id, p, "set")?,
                optional_whole(id, p, "row")?,
                optional_whole(id, p, "shape")?,
                optional_whole(id, p, "page")?,
            ),
            "window.renameDataSet" if flag(id, p, "close")? == Some(true) => {
                self.close_rename();
                Ok(())
            }
            "window.renameDataSet" => self.open_rename(optional_whole(id, p, "set")?),
            "window.sourceProperties" if flag(id, p, "close")? == Some(true) => {
                self.close_source_properties();
                Ok(())
            }
            "window.sourceProperties" => self.open_source_properties(optional_whole(id, p, "set")?),
            "window.columnSettings" if flag(id, p, "close")? == Some(true) => {
                self.close_column_settings();
                Ok(())
            }
            "window.columnSettings" => self.open_column_settings(optional_whole(id, p, "set")?),
            _ => self.external_data_arrange(optional_whole(id, p, "set")?, optional_text(id, p, "column")?),
        }
    }

    /// View, Show's launcher (`window.rulerGrid {close?}`): opens the Ruler & Grid dialog, or closes it.
    fn ruler_grid_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<()> {
        if flag(id, p, "close")?.unwrap_or(false) {
            self.close_ruler_grid();
            Ok(())
        } else {
            self.open_ruler_grid()
        }
    }

    /// Review, Reports, Shape Reports (`window.shapeReports {report?, close?}`): opens the Reports dialog, on the report named if one is, or closes it.
    fn shape_reports_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<()> {
        if flag(id, p, "close")?.unwrap_or(false) {
            self.close_reports_dialog();
            return Ok(());
        }
        if p.get("report").is_some_and(|v| !v.is_null() && !v.is_string()) {
            return Err(bad(id, "`report` must be text"));
        }
        let report = p.get("report").and_then(Value::as_str);
        let run = flag(id, p, "run")?.unwrap_or(false);
        self.open_reports_dialog(report).map_err(|words| bad(id, words))?;
        if run {
            self.open_run_step();
        }
        Ok(())
    }

    fn apply_window_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Value> {
        match id {
            "view.zoomIn" => self.zoom_step(true),
            "view.zoomOut" => self.zoom_step(false),
            "view.zoom" => {
                let percent = number(id, p, "percent")?.ok_or_else(|| bad(id, "missing `percent`"))?;
                let (x, y) = (number(id, p, "x")?, number(id, p, "y")?);
                let anchor = match (x, y) {
                    (Some(x), Some(y)) => Some(egui::pos2(x as f32, y as f32)),
                    (None, None) => None,
                    _ => return Err(bad(id, "`x` and `y` go together")),
                };
                self.zoom_to(percent / 100.0, anchor);
            }
            "view.fitPage" => self.fit(false),
            "view.fitWidth" => self.fit(true),
            "window.zoomDialog" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_zoom_dialog();
                } else {
                    self.open_zoom_dialog();
                }
            }
            "window.shapeReports" => self.shape_reports_command(id, p)?,
            "window.compareDrawings" => self.compare_command(id, p)?,
            "window.quickImport" | "window.dataSelector" => self.data_import_command(id, flag(id, p, "close")?.unwrap_or(false)),
            "window.rulerGrid" => self.ruler_grid_command(id, p)?,
            "window.colorsDialog" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_colors_dialog();
                } else {
                    let target = match p.get("target") {
                        Some(Value::String(word)) => word.as_str(),
                        _ => {
                            return Err(bad(
                                id,
                                "`target` must be fill, line, color, stop_color, line_stop_color, fill_background, shadow_color, glow_colour, depth_colour, contour_colour, background_color, data_graphic_fill, data_graphic_text or a theme_ colour of New Theme Colors",
                            ));
                        }
                    };
                    self.open_colors_dialog(target)?;
                }
            }
            "window.dataGraphicItem" => self.data_graphic_item_command(p)?,
            "window.newDataGraphic" | "window.editDataGraphic" => {
                self.data_graphic_edit_command(id, flag(id, p, "close")?.unwrap_or(false), optional_text(id, p, "name")?)?
            }
            "window.themeColors" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_theme_colours();
                } else {
                    let set = optional_text(id, p, "edit")?;
                    self.open_theme_colours(set)?;
                }
            }
            "window.find" => self.find_command(p)?,
            "view.pan" => {
                let (dx, dy) = (number(id, p, "dx")?.unwrap_or(0.0), number(id, p, "dy")?.unwrap_or(0.0));
                self.with_view(|v, _| v.pan_by(egui::vec2(dx as f32, dy as f32)));
            }
            // The View settings are the drawing's: the box turned is shown, and written into the drawing by `window.settings.set` (`window_settings.rs`).
            "view.grid" => {
                let on = flag(id, p, "on")?.unwrap_or(!self.ui.show_grid);
                self.turn_view_settings(WindowFlags { grid: Some(on), ..WindowFlags::default() });
            }
            "view.rulers" => {
                let on = flag(id, p, "on")?.unwrap_or(!self.ui.show_rulers);
                self.turn_view_settings(WindowFlags { rulers: Some(on), ..WindowFlags::default() });
            }
            "view.guides" => {
                let on = flag(id, p, "on")?.unwrap_or(!self.ui.show_guides);
                self.turn_view_settings(WindowFlags { guides: Some(on), ..WindowFlags::default() });
            }
            "view.connectionPoints" => {
                let on = flag(id, p, "on")?.unwrap_or(!self.ui.show_connection_points);
                self.turn_view_settings(WindowFlags { connection_points: Some(on), ..WindowFlags::default() });
            }
            // The drawing's own box (`autoconnect.set`: a change a save keeps and no undo step) and the program-wide switch over it.
            "view.autoConnect" => {
                let on = flag(id, p, "on")?.unwrap_or(!self.autoconnect_box());
                self.execute("autoconnect.set", &json!({ "on": on }))?;
            }
            "window.enableAutoConnect" => {
                self.ui.enable_autoconnect = flag(id, p, "on")?.unwrap_or(!self.ui.enable_autoconnect);
                self.autoconnect_settings_changed();
            }
            "window.snapGlue" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_snap_dialog();
                } else {
                    let name = text(id, p, "tab")?;
                    let tab = crate::snap_dialog::SnapTab::from_name(name)
                        .ok_or_else(|| bad(id, format!("no tab `{}`; the tabs are: General, Advanced", shown(name, 32))))?;
                    self.open_snap_dialog(tab)?;
                }
            }
            "window.layerProperties" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_layer_properties();
                } else {
                    self.open_layer_properties()?;
                }
            }
            "window.customProperties" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.ui.doc_properties = None;
                } else {
                    self.open_custom_properties()?;
                }
            }
            "window.defineShapeData" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_define_shape_data();
                } else if let Some(set) = optional_text(id, p, "set")? {
                    self.open_define_data_set(set)?;
                } else {
                    self.open_define_shape_data()?;
                }
            }
            "window.addShapeDataSet" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_add_data_set();
                } else {
                    self.open_add_data_set();
                }
            }
            "window.deleteShapeDataSet" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_delete_data_set();
                } else {
                    self.ask_delete_data_set(text(id, p, "name")?)?;
                }
            }
            "window.askShapeData" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_ask_data();
                } else {
                    let shape = number(id, p, "id")?
                        .filter(|n| *n >= 0.0 && n.fract() == 0.0 && *n <= f64::from(u32::MAX))
                        .ok_or_else(|| bad(id, "`id` must be a whole number, the shape"))?;
                    let page = match number(id, p, "page")? {
                        Some(n) if n >= 0.0 && n.fract() == 0.0 && n <= f64::from(u32::MAX) => n as u32,
                        Some(_) => return Err(bad(id, "`page` must be a whole number, the id of a page")),
                        None => self.current_page().ok_or_else(|| bad(id, "no document open"))?,
                    };
                    self.ask_for_data(page, shape as u32);
                }
            }
            "window.linkData" => self.link_data_command(p)?,
            "window.refreshAll" => return self.refresh_all_command(),
            "window.refreshData" => self.refresh_data_command(p)?,
            "window.configureRefresh" => self.configure_refresh_command(p)?,
            "window.autolinkAfterRefresh" => self.autolink_after_refresh_command(p)?,
            "window.selectMatchingRow" => self.select_matching_row_command(p)?,
            "window.linkRow" => return self.link_row_command(p),
            "window.unlinkFromRow" => return self.unlink_from_row(),
            "window.assignLayer" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_assign_layer();
                } else {
                    self.open_assign_layer()?;
                }
            }
            "window.containerAdd" | "window.containerDo" => self.container_window_command(id, p)?,
            "window.connectionPointsDo" => self.connection_points_window_command(p)?,
            "window.connectionMinGap" => self.connection_min_gap_command(p)?,
            "window.swimlaneDo" => self.swimlane_window_command(id, p)?,
            "window.orgChartDo" => self.org_window_command(p)?,
            // Change Style's Apply Automatic Layouts to Shape Styles: the window's own mark (`org_ui.rs`).
            "window.orgChartAutoLayout" => self.ui.org_auto_layout = flag(id, p, "on")?.unwrap_or(!self.ui.org_auto_layout),
            "window.ribbon" => self.ui.ribbon_collapsed = flag(id, p, "collapsed")?.unwrap_or(!self.ui.ribbon_collapsed),
            "window.shapes" => self.ui.shapes_collapsed = !flag(id, p, "shown")?.unwrap_or(self.ui.shapes_collapsed),
            "window.stencil" => {
                let which = text(id, p, "stencil")?;
                if !self.show_stencil(which) {
                    let names: Vec<String> = self.stencil_list().iter().map(|s| s.name.clone()).collect();
                    return Err(bad(id, format!("no stencil `{}`; the stencils are: {}", shown(which, 32), names.join(", "))));
                }
            }
            "window.shapeFilter" => self.set_shape_filter(text(id, p, "query")?),
            "shapes.search" => {
                let text = match p.get("text") {
                    None | Some(Value::Null) => None,
                    Some(Value::String(text)) => Some(text.as_str()),
                    Some(_) => return Err(bad(id, "`text` must be text")),
                };
                let mode = match p.get("mode") {
                    None | Some(Value::Null) => None,
                    Some(Value::String(mode)) => Some(mode.as_str()),
                    Some(_) => return Err(bad(id, "`mode` must be text")),
                };
                self.command_search(text, mode)?;
            }
            "shapes.moreResults" => self.command_more_results(text(id, p, "stencil")?)?,
            "shapes.openStencil" => {
                let path = match p.get("path") {
                    None | Some(Value::Null) => None,
                    Some(Value::String(path)) => Some(path.as_str()),
                    Some(_) => return Err(bad(id, "`path` must be text")),
                };
                self.command_open_stencil(path)?;
            }
            "shapes.closeStencil" => self.close_stencil(text(id, p, "id")?)?,
            "shapes.retryStencil" => self.command_retry_stencil(text(id, p, "id")?)?,
            "shapes.moveStencil" => {
                let (to, by) = (signed(id, p, "to")?, signed(id, p, "by")?);
                self.command_move_stencil(text(id, p, "id")?, to, by)?;
            }
            "shapes.insertSelected" => self.command_insert_selected()?,
            "shapes.copy" => self.command_copy_masters(optional_text(id, p, "master")?, optional_text(id, p, "stencil")?)?,
            "window.shapesFloat" => self.command_float_shapes(flag(id, p, "floating")?),
            "window.shapesTips" => {
                let shown = flag(id, p, "shown")?.unwrap_or(!self.shapes_tips());
                self.set_shapes_tips(shown);
            }
            "window.screentipStyle" => {
                let style = crate::help::ScreenTipStyle::from_word(text(id, p, "style")?)
                    .ok_or_else(|| bad(id, "`style` must be descriptions, names or none"))?;
                self.set_screentip_style(style);
            }
            "window.otherTips" => {
                let shown = flag(id, p, "shown")?.unwrap_or(!self.other_tips());
                self.set_other_tips(shown);
            }
            "window.tipKeys" => {
                let shown = flag(id, p, "shown")?.unwrap_or(!self.tip_keys());
                self.set_tip_keys(shown);
            }
            "window.collapseSearch" => {
                let on = flag(id, p, "on")?.unwrap_or(!self.search_collapsed());
                self.set_search_collapsed(on);
            }
            "window.recentNumber" => {
                let most = crate::recent_menu::MOST_RECENT_COUNT;
                let count = p
                    .get("count")
                    .and_then(Value::as_u64)
                    .and_then(|n| u32::try_from(n).ok())
                    .filter(|n| *n <= most)
                    .ok_or_else(|| bad(id, format!("`count` must be a whole number from 0 to {most}")))?;
                self.set_recent_count(count);
            }
            #[cfg(not(target_arch = "wasm32"))]
            "window.recoveryInterval" => {
                let minutes = p
                    .get("minutes")
                    .and_then(Value::as_u64)
                    .and_then(|value| u16::try_from(value).ok())
                    .filter(|value| *value <= crate::prefs_host::MOST_RECOVERY_MINUTES)
                    .ok_or_else(|| bad(id, "minutes must be a whole number from 0 to 120"))?;
                self.set_recovery_interval(minutes);
            }
            #[cfg(not(target_arch = "wasm32"))]
            "window.recover" => self.show_recovery(),
            "window.newScreenOnLaunch" => {
                let on = flag(id, p, "on")?.unwrap_or(!self.new_screen_on_launch());
                self.set_new_screen_on_launch(on);
            }
            "window.statusBar" => {
                let name = text(id, p, "item")?;
                let item = crate::status_menu::StatusItem::find(name)
                    .ok_or_else(|| bad(id, format!("`item` must be an item of the Customize Status Bar menu, not `{}`", shown(name, 40))))?;
                self.turn_status_item(item, flag(id, p, "shown")?);
            }
            "window.tab" => self.open_tab(text(id, p, "tab")?)?,
            "window.theme" => {
                self.ui.theme = match text(id, p, "theme")? {
                    "light" => egui::Theme::Light,
                    "dark" => egui::Theme::Dark,
                    other => return Err(bad(id, format!("`theme` must be light or dark, not `{}`", shown(other, 32)))),
                };
            }
            "window.backstage" => {
                let page = backstage_page(id, text(id, p, "page")?)?;
                if (page == Some(BackstagePage::Print) && !self.can_open_print())
                    || (page == Some(BackstagePage::Info) && self.session().document().is_none())
                {
                    return Err(EngineError::Disabled { cmd: id.to_owned(), reason: "no document open".to_owned() });
                }
                if page == Some(BackstagePage::Open) && self.browser_files() {
                    return Err(EngineError::Disabled { cmd: id.to_owned(), reason: "the browser version has no Open page".to_owned() });
                }
                self.ui.new_page.close_detail();
                self.ui.backstage = page;
            }
            "window.openView" => self.show_open_page(),
            "window.recent" => return self.recent_command(p),
            "window.templateDetail" => self.template_detail_command(p)?,
            "window.sampleDetail" => self.sample_detail_command(p)?,
            "print.set" => self.print_set(p)?,
            "print.start" => self.print_start(p)?,
            "window.headerFooter" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_print_header_footer();
                } else {
                    self.open_print_header_footer();
                }
            }
            "window.developer" => {
                self.ui.developer_tab = flag(id, p, "on")?.unwrap_or(!self.ui.developer_tab);
                if !self.ui.developer_tab && self.ui.tab == "Developer" {
                    self.ui.tab = crate::state::FIRST_TAB.to_owned();
                }
            }
            "window.developerMode" => {
                let on = flag(id, p, "on")?.unwrap_or(!self.developer_mode());
                self.set_developer_mode(on);
            }
            "window.keyTips" => self.set_keytips(flag(id, p, "show")?),
            "window.macKeyTips" => {
                let word = text(id, p, "key")?;
                let choice = crate::ribbon::keytips::MacKeyTips::from_word(word).ok_or_else(|| {
                    let [off, option, shift_option] = crate::ribbon::keytips::MacKeyTips::WORDS;
                    bad(id, format!("`key` must be {off}, {option} or {shift_option}"))
                })?;
                self.set_mac_keytips(choice);
            }
            "window.insertPage" => self.insert_page_at_end()?,
            "page.select" => self.select_page(number(id, p, "id")?.ok_or_else(|| bad(id, "missing `id`"))?)?,
            "tool.pointer" => self.set_tool(crate::edit::Tool::Pointer),
            "tool.connector" => self.set_tool(crate::edit::Tool::Connector),
            "window.textDialog" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_text_dialog();
                } else {
                    let name = text(id, p, "tab")?;
                    let tab = crate::text_dialog::TextTab::from_name(name).ok_or_else(|| {
                        bad(id, format!("no tab `{}`; the tabs are: Font, Character, Paragraph, Text Block, Tabs, Bullets", shown(name, 32)))
                    })?;
                    self.open_text_dialog(tab)?;
                }
            }
            "app.about" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_splash();
                } else {
                    self.show_about();
                }
            }
            "app.feedback" => return self.feedback_command(p),
            "app.ownWindow" => self.run_own_window(),
            "window.fullScreen" => self.run_full_screen(flag(id, p, "on")?),
            "app.closeWindow" => self.ask_to_close(),
            "window.presentation" => self.run_presentation(flag(id, p, "on")?),
            "app.licenses" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_licenses();
                } else {
                    // The About panel hands over to the window: both are modals, and the window is the one that is wanted.
                    self.close_splash();
                    self.open_licenses();
                }
            }
            "window.shapesheet"
            | "window.sheetTab"
            | "window.sheetClose"
            | "window.sheetDock"
            | "window.sheetView"
            | "window.sheetSections"
            | "window.sheetCollapse"
            | "window.sheetSelect"
            | "window.sheetEdit"
            | "window.sheetInsertRow"
            | "window.sheetDeleteRow"
            | "window.sheetInsertSection"
            | "window.sheetDeleteSection"
            | "window.sheetEditFormula"
            | "window.sheetAddRow" => self.sheet_window_command(id, p)?,
            "window.pane" => self.pane_command(text(id, p, "pane")?, flag(id, p, "shown")?)?,
            "window.dataField" => self.data_field_command(optional_text(id, p, "field")?)?,
            "window.dataGraphicPosition" => self.data_position_command(optional_text(id, p, "horizontal")?, optional_text(id, p, "vertical")?)?,
            "window.dataGraphicConfigure" => self.data_configure_command()?,
            "window.dataGraphicSelect" => self.data_graphic_select_command(text(id, p, "name")?)?,
            "window.renameDataGraphic" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_rename_data_graphic();
                } else {
                    self.open_rename_data_graphic(text(id, p, "name")?)?;
                }
            }
            "window.deleteDataGraphic" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_delete_data_graphic();
                } else {
                    self.delete_data_graphic_command(text(id, p, "name")?)?;
                }
            }
            "window.externalData" => self.external_data_command(flag(id, p, "shown")?, optional_text(id, p, "dock")?)?,
            "window.externalDataArrange"
            | "window.showLinkedRow"
            | "window.columnSettings"
            | "window.externalDataSelect"
            | "window.showLinkedShapes"
            | "window.renameDataSet"
            | "window.sourceProperties" => self.external_data_row_command(id, p)?,
            "window.help" => return self.help_command(p),
            "window.contextHelp" => return self.context_help_command(p),
            "window.masterHelp" => return self.master_help_command(p),
            "window.search" => return self.search_command(p),
            "window.paneDock" => {
                let with = match p.get("with") {
                    None | Some(Value::Null) => None,
                    Some(Value::String(w)) => Some(w.as_str()),
                    Some(_) => return Err(bad(id, "`with` must be text")),
                };
                self.pane_dock_command(text(id, p, "pane")?, with)?;
            }
            "window.paneTab" => self.pane_tab_command(text(id, p, "pane")?)?,
            "window.paneMove" => self.pane_move_command(text(id, p, "pane")?, flag(id, p, "up")?.ok_or_else(|| bad(id, "missing `up`"))?)?,
            "window.explorerBranch" => self.explorer_branch_command(text(id, p, "branch")?, flag(id, p, "open")?)?,
            "window.newComment" => {
                let whole = |key: &str| -> Result<Option<u32>> {
                    match p.get(key) {
                        None | Some(Value::Null) => Ok(None),
                        Some(v) => {
                            v.as_u64().and_then(|n| u32::try_from(n).ok()).map(Some).ok_or_else(|| bad(id, format!("`{key}` must be a whole number")))
                        }
                    }
                };
                self.new_comment_command(whole("id")?, whole("page")?)?;
            }
            "window.editText" => self.edit_text_command(optional_whole(id, p, "id")?)?,
            "window.showComment" => {
                let comment = p
                    .get("comment")
                    .and_then(Value::as_u64)
                    .and_then(|n| u32::try_from(n).ok())
                    .ok_or_else(|| bad(id, "`comment` must be a whole number"))?;
                self.show_comment_command(comment)?;
            }
            "window.stepComment" => self.step_comment_command(flag(id, p, "forward")?.unwrap_or(true))?,
            "window.altText" => {
                let of = optional_text(id, p, "of")?;
                self.alt_text_command(of, optional_whole(id, p, "id")?, optional_whole(id, p, "page")?)?;
            }
            "window.checkDiagram" => self.check_diagram_command()?,
            "window.showIssue" => {
                let issue = optional_whole(id, p, "issue")?.ok_or_else(|| bad(id, "missing `issue`"))?;
                self.show_issue_command(issue)?;
            }
            "window.ignoreIssue" => {
                let rule = flag(id, p, "rule")?.ok_or_else(|| bad(id, "missing `rule`"))?;
                let on = flag(id, p, "on")?.ok_or_else(|| bad(id, "missing `on`"))?;
                self.ignore_issue_command(rule, on)?;
            }
            "window.showIgnoredIssues" => self.show_ignored_command(flag(id, p, "on")?)?,
            "window.showFinding" => {
                let rule = text(id, p, "rule")?;
                let page = optional_whole(id, p, "page")?.ok_or_else(|| bad(id, "missing `page`"))?;
                let row = p.get("row").filter(|v| !v.is_null()).cloned();
                self.show_finding_command(rule, page, optional_whole(id, p, "shape")?, row)?;
            }
            "tool.area_select" => self.set_tool(crate::edit::Tool::AreaSelect),
            "tool.lasso_select" => self.set_tool(crate::edit::Tool::Lasso),
            "window.selectByType" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_select_by_type();
                } else {
                    self.open_select_by_type()?;
                }
            }
            "window.protection" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_protection();
                } else {
                    self.open_protection()?;
                }
            }
            "window.dropFiles" => return self.command_drop_files(p),
            "window.insertPicture" => {
                let path = match p.get("path") {
                    None | Some(Value::Null) => None,
                    Some(Value::String(path)) => Some(path.as_str()),
                    Some(_) => return Err(bad(id, "`path` must be text")),
                };
                self.command_insert_picture(path)?;
            }
            "window.relayout" => self.window_relayout(p)?,
            "window.relayoutOptions" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_relayout_dialog();
                } else {
                    self.open_relayout_dialog()?;
                }
            }
            "window.autoSpace" => self.window_autospace()?,
            "window.spacingOptions" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_spacing_dialog();
                } else {
                    self.open_spacing_dialog()?;
                }
            }
            "arrange.moveOffPageBreaks" => self.window_move_off_breaks()?,
            "arrange.avoidPageBreaks" => self.window_avoid_breaks(flag(id, p, "on")?)?,
            "arrange.rotate_diagram" => self.window_rotate_diagram(text(id, p, "how")?)?,
            "view.pageBreaks" => self.window_page_breaks(flag(id, p, "on")?)?,
            "window.callout" => {
                let style = match p.get("style") {
                    None | Some(Value::Null) => None,
                    Some(Value::String(style)) => Some(style.as_str()),
                    Some(_) => return Err(bad(id, "`style` must be text")),
                };
                self.insert_callout(style)?;
            }
            "window.calloutFields" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_callout_fields();
                } else {
                    self.callout_fields_command(p)?;
                }
            }
            "window.hyperlinks" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_links();
                } else {
                    self.open_links()?;
                }
            }
            "window.screenTip" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_screen_tip();
                } else {
                    self.open_screen_tip()?;
                }
            }
            "window.followLink" => {
                let shape = number(id, p, "id")?
                    .filter(|n| *n >= 0.0 && n.fract() == 0.0 && *n <= f64::from(u32::MAX))
                    .ok_or_else(|| bad(id, "`id` must be a whole number, the shape"))?;
                return self.command_follow_link(shape as u32);
            }
            "window.field" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_field();
                } else {
                    self.open_field()?;
                }
            }
            "window.symbols" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_symbols();
                } else {
                    self.open_symbols()?;
                }
            }
            "window.symbol" => {
                self.command_symbol(text(id, p, "text")?)?;
            }
            "edit.selectByType" => self.select_by_type_command(p)?,
            "edit.selectRegion" => self.select_region_command(p)?,
            "window.selectPartially" => self.ui.select_partial = flag(id, p, "on")?.unwrap_or(!self.ui.select_partial),
            "tool.text" => self.set_tool(crate::edit::Tool::Text),
            "tool.vertical_text" => self.set_tool(crate::edit::Tool::VerticalText),
            "tool.text_block" => self.set_tool(crate::edit::Tool::TextBlock),
            "tool.rectangle" | "tool.ellipse" | "tool.line" | "tool.freeform" | "tool.arc" | "tool.pencil" => {
                if let Some(pen) = crate::edit::tool_of_command(id) {
                    self.set_tool(crate::edit::Tool::Draw(pen));
                }
            }
            "draw.closeShape" => self.close_selected_shapes()?,
            "window.freeformSmoothing" => {
                let smoothing = number(id, p, "smoothing")?;
                let percent = number(id, p, "percent")?;
                match (smoothing, percent) {
                    (Some(_), Some(_)) => return Err(bad(id, "`smoothing` and `percent` name the same setting; give one, not both")),
                    (Some(smoothing), None) => {
                        if !(0.0..=10.0).contains(&smoothing) {
                            return Err(bad(id, "`smoothing` must be a number from 0 to 10"));
                        }
                        self.ui.freeform_smoothing = smoothing / 10.0;
                    }
                    (None, Some(percent)) => {
                        if !(0.0..=100.0).contains(&percent) {
                            return Err(bad(id, "`percent` must be a number from 0 to 100"));
                        }
                        self.ui.freeform_smoothing = percent / 100.0;
                    }
                    (None, None) => {}
                }
            }
            "format.rotateText" => self.rotate_text(number(id, p, "by")?.ok_or_else(|| bad(id, "missing `by`"))?)?,
            "window.pageSetup" => self.page_setup_command(p)?,
            "window.reorderPages" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.ui.page_setup.reorder = None;
                } else {
                    self.open_reorder_pages();
                }
            }
            "window.copyPagePicture" => self.copy_page_picture(optional_whole(id, p, "page")?)?,
            "edit.select" => self.select_by_command(p)?,
            "edit.selectAll" => self.select_all(),
            "format.shape" => self.format_shape(p)?,
            "format.gradient" => self.format_gradient(p)?,
            "format.shadow" => self.format_shadow(p)?,
            "format.reflection" | "format.glow" | "format.softEdges" | "format.bevel" | "format.rotation3d" => self.format_effect(id, p)?,
            "format.backgroundColor" => self.format_background_colour(p)?,
            "format.paper" => self.format_paper(flag(id, p, "on")?)?,
            "format.quickStyle" => self.format_quick_style(p)?,
            "format.allowThemes" => self.format_allow_themes(p)?,
            "format.removeTheme" => self.format_remove_theme()?,
            "format.options" => {
                let tab = match p.get("tab") {
                    None | Some(Value::Null) => None,
                    Some(Value::String(tab)) => Some(tab.as_str()),
                    Some(_) => return Err(bad(id, "`tab` must be text")),
                };
                let section = match p.get("section") {
                    None | Some(Value::Null) => None,
                    Some(Value::String(section)) => Some(section.as_str()),
                    Some(_) => return Err(bad(id, "`section` must be text")),
                };
                self.format_options_command(tab, section)?;
            }
            "format.painter" => {
                let to = match p.get("to") {
                    None | Some(Value::Null) => None,
                    Some(Value::Array(list)) => Some(
                        list.iter()
                            .take(65_536)
                            .map(|v| v.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(|| bad(id, "`to` must hold whole numbers")))
                            .collect::<Result<Vec<u32>>>()?,
                    ),
                    Some(_) => return Err(bad(id, "`to` must be an array of whole numbers")),
                };
                self.format_painter_command(flag(id, p, "on")?, flag(id, p, "keep")?.unwrap_or(false), to)?;
            }
            "format.text" => self.format_text(p)?,
            "format.toggle" => self.format_toggle(text(id, p, "what")?)?,
            "format.size" => self.format_size_step(text(id, p, "step")?)?,
            "arrange.rotate" => self.arrange_rotate(number(id, p, "by")?.ok_or_else(|| bad(id, "missing `by`"))?)?,
            "arrange.flip" => self.arrange_flip(text(id, p, "axis")?)?,
            "arrange.reverseEnds" => self.arrange_reverse_ends()?,
            "arrange.order" => self.arrange_order(text(id, p, "to")?)?,
            "arrange.align" => self.arrange_align(text(id, p, "how")?)?,
            "arrange.changeShape" => self.arrange_change_shape(text(id, p, "master")?, optional_text(id, p, "stencil")?)?,
            "arrange.group" => self.arrange_group()?,
            "arrange.ungroup" => self.arrange_ungroup()?,
            "arrange.convert_to_group" => self.arrange_convert_to_group(p.get("break_master").and_then(Value::as_bool) == Some(true))?,
            "arrange.add_to_group" => self.arrange_add_to_group()?,
            "arrange.remove_from_group" => self.arrange_remove_from_group()?,
            "operations.union" => self.run_shape_op(Op::Union)?,
            "operations.combine" => self.run_shape_op(Op::Combine)?,
            "operations.fragment" => self.run_shape_op(Op::Fragment)?,
            "operations.intersect" => self.run_shape_op(Op::Intersect)?,
            "operations.subtract" => self.run_shape_op(Op::Subtract)?,
            "operations.join" => self.run_shape_op(Op::Join)?,
            "operations.trim" => self.run_shape_op(Op::Trim)?,
            "operations.offset" => {
                let distance = number(id, p, "distance")?.ok_or_else(|| bad(id, "missing `distance`"))?;
                self.run_shape_op_with(Op::Offset, json!({ "distance": distance }))?;
            }
            "operations.fitCurve" => {
                let tolerance = number(id, p, "tolerance")?.ok_or_else(|| bad(id, "missing `tolerance`"))?;
                let mut args = json!({ "tolerance": tolerance });
                if let Some(flags) = p.get("flags").filter(|v| !v.is_null()) {
                    args["flags"] = flags.clone();
                }
                self.run_shape_op_with(Op::FitCurve, args)?;
            }
            "operations.offsetDialog" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_offset_dialog();
                } else {
                    self.open_offset_dialog();
                }
            }
            "operations.fitCurveDialog" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_fit_curve_dialog();
                } else {
                    self.open_fit_curve_dialog();
                }
            }
            "window.options" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_options_dialog();
                } else {
                    let name = text(id, p, "tab")?;
                    let tab = crate::options_dialog::OptionsTab::from_name(name).ok_or_else(|| {
                        let names: Vec<&str> = crate::options_dialog::OptionsTab::ALL.iter().map(|tab| tab.name()).collect();
                        bad(id, format!("no tab `{}`; the tabs that work are: {}", shown(name, 32), names.join(", ")))
                    })?;
                    self.open_options_dialog(tab);
                }
            }
            "clipboard.copy" => self.clipboard_copy()?,
            "clipboard.copyDrawio" => self.clipboard_copy_drawio()?,
            "clipboard.cut" => self.clipboard_cut()?,
            "clipboard.paste" => self.clipboard_paste(number(id, p, "x")?, number(id, p, "y")?)?,
            "window.pasteSpecial" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_paste_special();
                } else {
                    let at = match (number(id, p, "x")?, number(id, p, "y")?) {
                        (Some(x), Some(y)) => Some((x, y)),
                        (None, None) => None,
                        _ => return Err(bad(id, "`x` and `y` go together: give both or neither")),
                    };
                    match optional_text(id, p, "format")? {
                        Some(word) => {
                            let format = crate::system_clipboard::PasteFormat::from_id(word).ok_or_else(|| {
                                bad(
                                    id,
                                    format!("no format `{}`; the formats are: {}", shown(word, 32), crate::system_clipboard::paste_format_words()),
                                )
                            })?;
                            self.paste_special_as(format, at)?;
                        }
                        None => self.open_paste_special(at)?,
                    }
                }
            }
            "window.pasteAsHyperlink" => {
                let at = match (number(id, p, "x")?, number(id, p, "y")?) {
                    (Some(x), Some(y)) => Some((x, y)),
                    (None, None) => None,
                    _ => return Err(bad(id, "`x` and `y` go together: give both or neither")),
                };
                self.paste_as_hyperlink(at)?;
            }
            "clipboard.duplicate" => self.clipboard_duplicate(number(id, p, "dx")?, number(id, p, "dy")?)?,
            other => return Err(EngineError::UnknownCommand(shown(other, 64))),
        }
        Ok(self.window_state())
    }

    /// The window state a window command answers with.
    pub fn window_state(&self) -> Value {
        // The view as the next frame draws it, so that what a pan or a zoom just did is in the answer (`canvas.rs`, `shown_view`).
        let view = self.shown_view().map(|(view, _)| view);
        let mut state = json!({
            "tab": self.ui.tab,
            "ribbonCollapsed": self.ui.ribbon_collapsed,
            "shapesCollapsed": self.ui.shapes_collapsed,
            "stencil": self.ui.stencils.list.as_ref().and_then(|list| {
                let chosen = self.ui.stencils.current.as_ref().and_then(|id| list.iter().find(|s| &s.id == id));
                chosen.or(list.first()).map(|s| s.id.clone())
            }),
            "shapeFilter": self.ui.stencils.filter,
            "shapeFilterCount": self.shape_filter_count(),
            "grid": self.ui.show_grid,
            "rulers": self.ui.show_rulers,
            "guides": self.ui.show_guides,
            "connectionPoints": self.ui.show_connection_points,
            "guide": self.ui.edit.guide(),
            "page": self.ui.page,
            "zoomPercent": view.map(|v| (v.zoom * 1000.0).round() / 10.0),
            "backstage": self.ui.backstage.map(BackstagePage::name),
            "theme": if self.ui.theme == egui::Theme::Dark { "dark" } else { "light" },
            // Where the page is on the screen, in points (left, top, width, height), and points to a paper inch: what a client needs to aim
            // a drag at a place of the page.
            "pageRect": self.shown_page_rect(),
            "pointsPerInch": view.map(|v| v.scale()),
            "tool": self.ui.edit.tool.name(),
            "formatPainter": self.format_painter_state(),
            "textBlock": self.text_block_shown().map(|b| json!({"corners": b.corners, "pin": b.pin, "direction": b.direction})),
            "panes": self.panes_state(),
            "explorerOpen": self.explorer_state(),
            "textDialog": self.text_dialog_tab(),
            "pageSetup": self.page_setup_tab(),
            "reorderPages": self.reorder_pages_open(),
            "snapGlue": self.snap_dialog_tab(),
            "zoomDialog": self.zoom_dialog_choice(),

            "options": self.options_dialog_tab(),
            "selection": self.ui.edit.selection(),
            "editingText": self.ui.edit.editing_text(),
            "dirty": self.is_dirty(),
            "print": self.print_state_json(),
            // Where the drag in progress would land, and the `snap` the last drag's command answered with.
            "drag": self.drag_preview().map(|d| json!({
                "delta": d.delta,
                "sized": d.sized,
                "turned": d.turned,
                "corners": d.corners,
                "guideAt": d.guide_at,
                "snap": d.snap,
                "marks": d.marks.iter().map(crate::edit::snapping::mark_json).collect::<Vec<_>>(),
            })),
            "lastSnap": self.last_snap(),
        });
        // Not in the `json!` above: it is at the macro's recursion limit. The splash or About panel while it is up (`start` or `about`), else null.
        if let Some(map) = state.as_object_mut() {
            map.insert("splash".to_owned(), json!(self.splash_kind().map(crate::splash::SplashKind::name)));
            // The guides selected, by `ID`: none, one (which `guide` names too) or several (Select by Type › Guides takes every guide of the page).
            map.insert("selectedGuides".to_owned(), json!(self.ui.edit.guides()));
            // The shapes a move lock holds in the drag in progress, each with how far its ghost goes (`DragPreview::locked`).
            if let (Some(drag), Some(preview)) = (map.get_mut("drag").and_then(Value::as_object_mut), self.drag_preview()) {
                drag.insert(
                    "locked".to_owned(),
                    json!(preview.locked.iter().map(|(id, by)| json!({"id": id, "by": [by.0, by.1]})).collect::<Vec<_>>()),
                );
                // Where a dragged guide point would land, else null.
                drag.insert("guidePoint".to_owned(), json!(preview.guide_point.map(|p| json!({"x": p.0, "y": p.1}))));
            }
            // The Paste Special dialog (`null` when closed): where it is, the formats listed, the one selected and what it said (`paste_special.rs`).
            map.insert("pasteSpecial".to_owned(), self.paste_special_state());
            // Presentation Mode: `null` while it is off, else the page it shows and where (`presentation.rs`).
            map.insert("presentation".to_owned(), self.presentation_state());
            // The tool the Drawing Tools split button's own part shows and runs: the drawing tool used last, `rectangle` in a new window.
            map.insert("drawingTool".to_owned(), json!(self.drawing_tools_tool().name()));
            // The Offset dialog (the distance in its box) and the Fit Curve dialog (the tolerance in its box and the flags the boxes say), `null` when closed (`operations_dialog.rs`).
            map.insert("offsetDialog".to_owned(), json!(self.offset_dialog_text()));
            map.insert("shapeReports".to_owned(), json!(self.reports_dialog_choice()));
            map.insert("shapeReportsMessage".to_owned(), json!(self.reports_dialog_message()));
            // Compare Drawings (`null` when nothing of it is open): the dialog, whether a comparison is running, the pane's totals and the line chosen (`compare_ui.rs`).
            map.insert("compareDrawings".to_owned(), self.compare_state());
            // Quick Import and the Data Selector, each `null` while it is closed: the stage or page, the file and what was chosen of it, and what the dialog says (`quick_import.rs`, `data_selector.rs`).
            map.insert("quickImport".to_owned(), self.quick_import_state());
            map.insert("dataSelector".to_owned(), self.data_selector_state());
            map.insert("shapeReportsRun".to_owned(), self.reports_dialog_run());
            map.insert(
                "fitCurveDialog".to_owned(),
                json!(self.fit_curve_dialog_state().map(|(tolerance, flags)| json!({"tolerance": tolerance, "flags": flags}))),
            );
            // The Third-party licences window while it is open: its rows and where it is scrolled to; else null.
            map.insert("licenses".to_owned(), self.licenses_state());
            // The desktop's recovery copies: the minutes between them (0: off), how many the list holds and whether its card is open; the browser has none.
            #[cfg(not(target_arch = "wasm32"))]
            map.insert("recovery".to_owned(), self.recovery_state());
            // The list of recent drawings: how many entries it has, and the place the Open page shows; never a path of the list.
            map.insert("recentCount".to_owned(), json!(self.recent.count()));
            map.insert("openPlace".to_owned(), json!(self.ui.open_place.name()));
            map.insert("autoConnect".to_owned(), self.autoconnect_state());
            // The External Data window: whether it is open, where it docks, the data sets of its tabs and the one in front (`external_data/mod.rs`).
            map.insert("externalData".to_owned(), self.external_data_state());
            // The search for shapes (`null` when none is shown): the words, the mode, how many masters matched, and whether it reached the end.
            map.insert("shapeSearch".to_owned(), self.shape_search_state());
            // The Shapes window: floating, the selected masters, the part that has the keyboard, the order of the stencil titles and the tiles' tips.
            for (key, value) in self.shapes_pane_state() {
                map.insert(key.to_owned(), value);
            }
            // The option "Select shapes partially within area", and the Select by Type dialog (`null` when it is closed, else what is ticked).
            map.insert("selectPartially".to_owned(), json!(self.ui.select_partial));
            // The least distance between the points a doubling makes, in paper inches (`edit/conn_edges.rs`).
            map.insert("connectionMinGap".to_owned(), json!(self.connection_min_gap()));
            // Options, General and Advanced: what the tips show (`help/tips.rs`), and whether the search box is a magnifier. Show Shapes window ScreenTips is `shapesTips`.
            map.insert("screentipStyle".to_owned(), json!(self.screentip_style().word()));
            map.insert("otherTips".to_owned(), json!(self.other_tips()));
            map.insert("tipKeys".to_owned(), json!(self.tip_keys()));
            map.insert("collapseSearch".to_owned(), json!(self.search_collapsed()));
            // Options, Advanced, Show this number of Recent Documents (`recent_menu.rs`): the number of recent drawings the list keeps, not how many it has (`recentCount`).
            map.insert("recentNumber".to_owned(), json!(self.recent_count()));
            // Options, Advanced, Show New screen on launch (`launch.rs`): what the next start shows.
            map.insert("newScreenOnLaunch".to_owned(), json!(self.new_screen_on_launch()));
            // Options, Advanced, General, Run in developer mode.
            map.insert("developerMode".to_owned(), json!(self.developer_mode()));
            // Options, Advanced, Show KeyTips with (`ribbon/keytips.rs`): what shows them on a Mac desktop.
            map.insert("macKeyTips".to_owned(), json!(self.mac_keytips().word()));
            // The status bar's items as Customize Status Bar lists them: each with its key, its name, whether its part is shown, whether the bar has one, and its value.
            map.insert("statusBar".to_owned(), self.status_bar_state());
            map.insert("selectByType".to_owned(), self.select_by_type_state());
            // The Protection dialog (`null` when it is closed, else the shapes and what each box shows: true, false or "mixed").
            map.insert("protection".to_owned(), self.protection_state());
            map.insert("calloutFields".to_owned(), self.callout_fields_state());
            // The Schedule stencils' drop dialog (`null` when closed), with the command and params OK would send (`schedule_dialogs.rs`).
            map.insert("scheduleDialog".to_owned(), self.schedule_dialog_state());
            // The Repeat Plants card of a plant (`null` when closed), with its counts and the line under them (`garden_dialogs.rs`).
            map.insert("repeatPlants".to_owned(), self.repeat_plants_state());
            // The Colors dialog (`null` when closed), the Recent Colors, and the theme or variant shown on the page under the pointer.
            map.insert("colorsDialog".to_owned(), self.colors_dialog_state());
            // The New Theme Colors or Edit Theme Colors dialog (`null` when closed): its title, name, colours, why OK is quiet and the last refusal.
            map.insert("themeColors".to_owned(), self.theme_colours_state());
            // The Edit Item dialog (`null` when closed): its title, the item as OK would send it, what is greyed and the last refusal.
            map.insert("dataGraphicItem".to_owned(), self.data_graphic_item_state());
            // The Edit Data Graphic or New Data Graphic dialog (`null` when closed): its title, its items, the default position, the options and the last refusal.
            map.insert("dataGraphicEdit".to_owned(), self.data_graphic_edit_state());
            map.insert("recentColours".to_owned(), json!(self.recent_colours().iter().map(|c| c.hex()).collect::<Vec<_>>()));
            map.insert("themePreview".to_owned(), self.theme_preview_state());
            // The pictures of the Effects and Connectors tiles: how many the window has made (`ribbon/scheme_tiles.rs`).
            map.insert("themeTiles".to_owned(), self.scheme_tiles_state());
            map.insert("find".to_owned(), self.find_state());
            // The Insert tab: the dialogs of Link, Field and Symbol (`null` when closed), whether the picture chooser is asked for or on the screen, and the last address handed to the system.
            map.insert("hyperlinks".to_owned(), self.links_state());
            map.insert("screenTip".to_owned(), self.screen_tip_state());
            map.insert("field".to_owned(), self.field_state());
            map.insert("symbols".to_owned(), self.symbol_state());
            map.insert("pictureDialog".to_owned(), json!(self.picture_dialog_open()));
            // The file dialog that is open now (`open`, `save`, `export`, `picture`, `stencil` or `print`), or null: one at a time (`file_dialog.rs`).
            map.insert("fileDialog".to_owned(), json!(self.file_dialog().map(crate::FileDialog::word)));
            map.insert("openedUrl".to_owned(), json!(self.ui.insert.last_url));
            // The drag in progress with a drawing tool, and the Freeform tool's smoothing on its 0 to 10 scale (`edit/draw.rs`).
            map.insert("drawing".to_owned(), self.drawing_state());
            map.insert("freeformSmoothing".to_owned(), json!((self.freeform_smoothing() * 10.0).round()));
            // The handles on the legs of the connector selected, its reroute setting and the drag of a leg (`edit/legs.rs`).
            map.insert("legs".to_owned(), self.legs_state());
            // The control handles of the shape selected and the drag of one (`edit/controls.rs`).
            map.insert("controls".to_owned(), self.controls_state());
            map.insert("points".to_owned(), self.points_state());
            // Whether the Layer Properties and Assign to Layer dialogs are open, and the New Layer dialog over one of them (`layers_dialog.rs`).
            map.insert("layerProperties".to_owned(), json!(self.layer_properties_open()));
            // The Define Shape Data dialog and the question a drop asks (`null` when closed; `shape_data.rs`).
            map.insert("shapeData".to_owned(), self.shape_data_state());
            // The Automatic Link wizard and the question before a link takes another's place (`null` when closed; `link_data_wizard.rs`).
            map.insert("linkData".to_owned(), self.link_data_state());
            // Refresh Data, the question before a file is read, the boxes of data sets that could not be read, Configure Refresh, the Refresh Conflicts pane's list and Select Matching Row, `null` when closed (`refresh_data.rs`).
            map.insert("refresh".to_owned(), self.refresh_state());
            // What the Shape Data Sets window has chosen and ticked (`panes/shape_data_sets.rs`).
            map.insert("shapeDataSets".to_owned(), self.data_sets_pane_state());
            map.insert("assignLayer".to_owned(), json!(self.assign_layer_open()));
            map.insert("newLayer".to_owned(), json!(self.new_layer_open()));
            // The containers among the shapes selected, and the containers that hold a member selected (`container_ui.rs`).
            map.insert("container".to_owned(), self.container_state());
            // Whether the page has swimlanes, how they lie and which parts are selected (`swimlane_ui.rs`).
            map.insert("swimlane".to_owned(), self.swimlane_state());
            map.insert("orgChart".to_owned(), self.org_state());
            // Re-Layout Page: the style the Configure Layout dialog has (`null` when closed), whether Spacing Options is open, and the Page Breaks box.
            map.insert("relayoutDialog".to_owned(), json!(self.relayout_dialog_style()));
            map.insert("spacingDialog".to_owned(), json!(self.spacing_dialog_open()));
            // The Ruler & Grid dialog (`null` when closed): what each field of each axis holds, the unit and the words of a refusal (`ruler_grid_dialog.rs`).
            map.insert("rulerGrid".to_owned(), self.ruler_grid_state());
            // The Page Setup dialog's Layout and Routing draft, its Spacing dialog and its preview (`null` while the dialog is closed; `page_setup/routing.rs`).
            map.insert("pageSetupRouting".to_owned(), self.page_setup_routing_state());
            // The Page Setup dialog's draft: the page, `new` for a page not made yet, the name, the Type, the background and the units (`null` while it is closed).
            map.insert("pageSetupDraft".to_owned(), self.page_setup_draft_state());
            // The Drawing Scale tab's draft: the choice, the family and scale of the two boxes, the custom boxes (`null` while the dialog is closed).
            map.insert("pageSetupScale".to_owned(), self.page_setup_scale_state());
            // The Page Size tab's draft (the choice, the family, the size, the custom size, the way round) and the Preview (the paper and the page OK would
            // leave, the sheets, the print zoom, the three lines); `null` while the dialog is closed.
            map.insert("pageSetupSize".to_owned(), self.page_setup_size_state());
            map.insert("pageSetupPreview".to_owned(), self.page_setup_preview_state());
            map.insert("pageBreaks".to_owned(), json!(self.page_breaks_box()));
            // The ShapeSheet windows: tabs, dock, toggles, focus, the sections and lines of the tab on top (`sheet/mod.rs`).
            map.insert("sheet".to_owned(), self.sheet_state_json());
            // The Alt Text section of Format Shape and the Accessibility pane, while they are on the screen (`null` otherwise): what the boxes show and why one is quiet; the findings and the one selected.
            map.insert("altText".to_owned(), self.alt_text_state());
            map.insert("accessibility".to_owned(), self.accessibility_state());
            // The Issues pane while it is on the screen (`null` otherwise): the issues listed, the one selected and the status line (`panes/issues.rs`).
            map.insert("issues".to_owned(), self.issues_state());
            // The ribbon's KeyTips (`null` while no box shows): the level, `first`, `File` or a tab's label, what is typed of a two-character key, and the folded group's `card` or the `menu` the boxes are in.
            map.insert("keyTips".to_owned(), self.keytips_state());
            // The Help pane (`null` while it is closed): what it shows (`help/mod.rs`).
            map.insert("help".to_owned(), json!(self.pane_open(crate::panes::Pane::Help).then(|| self.help_answer())));
            map.insert("search".to_owned(), self.search_state());
        }
        state
    }

    /// `window.pageSetup`: opens the Page Setup dialog on a tab, or closes it.
    fn page_setup_command(&mut self, p: &Map<String, Value>) -> Result<()> {
        const ID: &str = "window.pageSetup";
        if flag(ID, p, "close")?.unwrap_or(false) {
            self.close_page_setup();
            return Ok(());
        }
        let name = text(ID, p, "tab")?;
        let tab = crate::page_setup::DialogTab::from_name(name).ok_or_else(|| {
            let names: Vec<&str> = crate::page_setup::DialogTab::ALL.iter().map(|t| t.name()).collect();
            bad(ID, format!("no tab `{}`; the tabs are: {}", shown(name, 32), names.join(", ")))
        })?;
        let page = match number(ID, p, "page")? {
            None => None,
            Some(n) => Some(
                u32::try_from(n as i64)
                    .ok()
                    .filter(|id| n >= 0.0 && n.fract() == 0.0 && self.session().document().is_some_and(|d| d.page(*id).is_some()))
                    .ok_or_else(|| bad(ID, "no page has that id"))?,
            ),
        };
        // A page not made yet: Insert, New Page, Background Page... sends `new: background`.
        match optional_text(ID, p, "new")? {
            None => self.open_page_setup(tab, page),
            Some(word) => {
                let kind = crate::page_setup::NewPage::from_word(word)
                    .ok_or_else(|| bad(ID, format!("`new` is `{}`; it takes background or foreground", shown(word, 32))))?;
                self.open_new_page_setup(tab, page, kind)
            }
        }
    }

    /// `edit.selectRegion`: selects what `select.by_region` takes for the page on view, with the window's option unless `partial` is given, after what was selected when `add` is true.
    fn select_region_command(&mut self, p: &Map<String, Value>) -> Result<()> {
        const ID: &str = "edit.selectRegion";
        let page = self.current_page().ok_or_else(|| bad(ID, "no document open"))?;
        let add = flag(ID, p, "add")?.unwrap_or(false);
        let mut params = Map::new();
        for key in ["polygon", "rect", "partial"] {
            if let Some(value) = p.get(key) {
                params.insert(key.to_owned(), value.clone());
            }
        }
        let base = if add && self.ui.edit.selection_page() == Some(page) { self.ui.edit.selection().to_vec() } else { Vec::new() };
        self.select_in_region(page, Value::Object(params), base)
    }

    fn select_by_command(&mut self, p: &Map<String, Value>) -> Result<()> {
        const ID: &str = "edit.select";
        let Some(Value::Array(list)) = p.get("ids") else { return Err(bad(ID, "`ids` must be an array of whole numbers")) };
        let mut ids = Vec::with_capacity(list.len().min(65_536));
        for value in list.iter().take(65_536) {
            let id = value.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(|| bad(ID, "`ids` must hold whole numbers"))?;
            ids.push(id);
        }
        self.select(&ids);
        Ok(())
    }

    fn open_tab(&mut self, label: &str) -> Result<()> {
        let names = crate::ribbon::spec::tab_names(self.tab_context());
        match names.iter().find(|n| n.eq_ignore_ascii_case(label)) {
            Some(&crate::ribbon::spec::FILE_TAB) => self.ui.backstage = Some(BackstagePage::Home),
            Some(name) => {
                self.ui.tab = (*name).to_owned();
                self.ui.ribbon_collapsed = false;
            }
            None => return Err(bad("window.tab", format!("no tab `{}`; the tabs are: {}", shown(label, 32), names.join(", ")))),
        }
        Ok(())
    }

    /// The tabs that show now.
    pub fn tab_context(&self) -> crate::ribbon::spec::TabContext {
        crate::ribbon::spec::TabContext {
            developer: self.ui.developer_tab,
            org_chart: self.org_chart_present(),
            container: self.container_selected(),
            swimlane: self.swimlane_present(),
            sheet: self.sheet_tab_shown(),
        }
    }

    /// Whether `window.insertPage` can run: a drawing is open and the page on view is one that is not a background.
    fn insert_page_enabled(&self) -> std::result::Result<(), String> {
        let Some(doc) = self.session().document() else { return Err("no document open".to_owned()) };
        let page = self.ui.page.filter(|p| doc.page(*p).is_some()).or_else(|| doc.first_foreground_page().map(|p| p.id));
        match page.and_then(|p| doc.page(p)) {
            Some(page) if !page.background => Ok(()),
            Some(_) => Err("the page on view is a background page".to_owned()),
            None => Err("the drawing has no page".to_owned()),
        }
    }

    /// `window.insertPage`: adds a foreground page at the end, like the page on view in its setup, and shows it.
    /// The selection plays no part (`add_page_like_and_show`, which Insert's New Page and Blank Page share).
    fn insert_page_at_end(&mut self) -> Result<()> {
        const ID: &str = "window.insertPage";
        let page = self.current_page().ok_or_else(|| bad(ID, "no document open"))?;
        let foreground = self.session().document().and_then(|doc| doc.page(page)).is_some_and(|page| !page.background);
        if !foreground {
            return Err(EngineError::Disabled { cmd: ID.to_owned(), reason: "the page on view is a background page".to_owned() });
        }
        self.add_page_like_and_show(page)?;
        Ok(())
    }

    fn select_page(&mut self, id: f64) -> Result<()> {
        let wanted = u32::try_from(id as i64).ok().filter(|_| id >= 0.0 && id.fract() == 0.0);
        let Some(doc) = self.session().document() else { return Err(bad("page.select", "no document open")) };
        match wanted.filter(|w| doc.page(*w).is_some()) {
            Some(page) => {
                self.ui.page = Some(page);
                Ok(())
            }
            None => Err(bad("page.select", "no page has that id")),
        }
    }

    /// The page the drawing area shows: the one chosen if the document still has it, else the first.
    pub fn current_page(&mut self) -> Option<u32> {
        let doc = self.session().document()?;
        let chosen = self.ui.page.filter(|p| doc.page(*p).is_some());
        // The first tab: the first foreground page, or the first page there is when every page is a background.
        let page = chosen.or_else(|| crate::page_tabs::tab_order(doc).first().map(|(id, _)| *id));
        self.ui.page = page;
        page
    }

    /// The size of the current page in inches.
    pub fn current_page_size(&mut self) -> (f64, f64) {
        let Some(page) = self.current_page() else { return DEFAULT_PAGE_INCHES };
        self.page_settings_now(page).map_or(DEFAULT_PAGE_INCHES, |s| s.size)
    }

    pub(crate) fn view_area(&self) -> egui::Rect {
        self.ui.canvas_rect.unwrap_or_else(fallback_area)
    }

    /// Changes the current page's view with `f`, which is given the view and the drawing area. A page with no view yet
    /// starts from Fit.
    pub(crate) fn with_view(&mut self, f: impl FnOnce(&mut View, egui::Rect)) {
        let Some(page) = self.current_page() else { return };
        let area = self.view_area();
        let size = self.current_page_size();
        let view = self.ui.views.entry(page).or_insert_with(|| View::fit_page(area, size));
        f(view, area);
    }

    /// The zoom of the current page, as a fraction.
    pub fn zoom(&self) -> f64 {
        self.ui.page.and_then(|p| self.ui.views.get(&p)).map_or(1.0, |v| v.zoom)
    }

    /// Zooms the current page to `zoom` about `anchor`, else the middle of the drawing area; the view holds it to 1% and the page's top (`View::zoom_about`).
    pub(crate) fn zoom_to(&mut self, zoom: f64, anchor: Option<egui::Pos2>) {
        self.with_view(|v, area| v.zoom_about(area, anchor.unwrap_or(area.center()), zoom));
    }

    /// The zoom keys (`view.zoomIn`, `view.zoomOut`): the next preset at least a quarter away, about the middle of the drawing area.
    fn zoom_step(&mut self, up: bool) {
        let (zoom, top) = self.ui.page.and_then(|p| self.ui.views.get(&p)).map_or((1.0, TOP_FLOOR), |v| (v.zoom, v.top));
        self.zoom_to(view::key_step(zoom, up, top), None);
    }

    /// Fit Page and Page Width, keeping the page's top the view had.
    pub(crate) fn fit(&mut self, width: bool) {
        let size = self.current_page_size();
        self.with_view(|v, area| {
            let top = v.top;
            *v = if width { View::fit_width(area, size) } else { View::fit_page(area, size) };
            v.top = v.top.max(top);
        });
    }
}

fn backstage_page(cmd: &str, page: &str) -> Result<Option<BackstagePage>> {
    if page.eq_ignore_ascii_case("close") {
        return Ok(None);
    }
    BackstagePage::from_name(page)
        .map(Some)
        .ok_or_else(|| bad(cmd, format!("no File view page `{}`; the pages are Home, New, Open, Info, Print, or close", shown(page, 32))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_window_command_has_a_parameter_doc_the_engine_can_read() {
        for c in UI_COMMANDS {
            param_keys(c.params).unwrap_or_else(|e| panic!("{}: {e}", c.id));
        }
        let mut ids: Vec<_> = UI_COMMANDS.iter().map(|c| c.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), UI_COMMANDS.len(), "an id is listed twice");
    }

    /// A label being typed is sent before a shape operation changes the drawing, as it is before every command that changes it.
    #[test]
    fn a_shape_operation_ends_the_text_edit_that_is_open() {
        for op in crate::operations::OPERATIONS {
            assert!(ends_text_edit(crate::operations::command_of(op)), "{}", crate::operations::command_of(op));
        }
        assert!(!ends_text_edit("view.zoomIn"), "zoom leaves the box open");
    }

    #[test]
    fn no_window_command_shares_an_id_with_an_engine_command() {
        for c in UI_COMMANDS {
            assert!(find_command(c.id).is_none(), "{} is in both registries", c.id);
        }
    }
}
