//! What the window itself remembers: the tab that is open, which panels are folded, the view of each page.
//!
//! None of it is the document. It is the window's, so it is changed by the window's commands (`commands.rs`), not
//! by the engine's, and nothing here is saved: the View settings it draws from (the grid, the rulers, the guides, the connection points) are the drawing's
//! And are here as the drawing showed them when a command last ended (`window_settings.rs`).

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::Receiver;

use egui::{Rect, Theme};

use crate::canvas::picture::Pictures;
use crate::canvas::view::View;
use crate::edit::EditState;
use crate::file_open::FilePicker;
use crate::stencils::cache::{Figures, Icons};
use crate::stencils::{AvailableStencil, Scratch, StencilInfo};

/// The ribbon tab open when the window starts.
pub const FIRST_TAB: &str = "Home";

/// The pages of the File view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackstagePage {
    Home,
    New,
    /// The Open page: its places Recent, This PC and Browse, and the list of recent drawings. Not in the browser version.
    Open,
    /// The Info page: the drawing's summary fields, edited in place, and a button for its custom properties. Needs a drawing.
    Info,
    Print,
}

impl BackstagePage {
    /// The page's name, as the rail shows it and as `window.backstage` takes it.
    pub const fn name(self) -> &'static str {
        match self {
            BackstagePage::Home => "Home",
            BackstagePage::New => "New",
            BackstagePage::Open => "Open",
            BackstagePage::Info => "Info",
            BackstagePage::Print => "Print",
        }
    }

    /// The page named `name`, in any case.
    pub fn from_name(name: &str) -> Option<BackstagePage> {
        [BackstagePage::Home, BackstagePage::New, BackstagePage::Open, BackstagePage::Info, BackstagePage::Print]
            .into_iter()
            .find(|p| p.name().eq_ignore_ascii_case(name))
    }
}

/// The places of the Open page: Browse is a button, not a place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OpenPlace {
    /// The list of recent drawings, its Drawings tab.
    #[default]
    Recent,
    /// This computer: a word and the Open dialog.
    ThisPc,
}

impl OpenPlace {
    /// The place's name, as the page shows it and as `window.state` says it.
    pub const fn name(self) -> &'static str {
        match self {
            OpenPlace::Recent => "Recent",
            OpenPlace::ThisPc => "This PC",
        }
    }
}

/// The window's own state.
pub struct UiState {
    /// The open ribbon tab, by its label.
    pub tab: String,
    /// The ribbon is folded to the tab row.
    pub ribbon_collapsed: bool,
    /// The Shapes window is folded to a strip.
    pub shapes_collapsed: bool,
    /// The grid shows (View, Show). **What the drawing shows** (`window_settings.rs`): on for a drawing that holds no windows part (a new one),
    /// its drawing window's `ShowGrid` for one that does, and off where that holds none. Turning the box writes it into the
    /// drawing, which a save keeps.
    pub show_grid: bool,
    /// The display's scaling of the last frame: device pixels to a point (egui's `pixels_per_point`), which the grid drawn and the lines a drag snaps to depend on
    /// (`DiacraftApp::scaling`).
    pub scaling: f64,
    /// The rulers show. As the grid: on with no windows part, the drawing window's `ShowRulers` with one, off where that holds none.
    pub show_rulers: bool,
    /// The guides show (View, Show, Guides). On with no windows part; the drawing window's `ShowGuides` with one, and on where that holds none.
    pub show_guides: bool,
    /// The connection points of the shapes in view are marked whatever the tool (View, Visual Aids, Connection Points). Off, they are marked only
    /// while the Connector tool is on or a connector's end is dragged, as before. Off with no windows part; the drawing window's `ShowConnectionPoints`
    /// with one, and off where that holds none.
    pub show_connection_points: bool,
    /// The program-wide "Enable AutoConnect" setting (File, Options, Advanced): **on at first**, as the specification says it is, and the window's
    /// own (not saved, like the Developer tab). Off, no drawing shows AutoConnect arrows and the View box is greyed out. The drawing's own box
    /// is the drawing's (`autoconnect.set`).
    pub enable_autoconnect: bool,
    /// The program-wide "Select shapes partially within area" setting (File, Options, Advanced): **off at first**, as the page states, and the window's own (not
    /// saved). On, a net or a loop takes the shapes it touches as well as those wholly inside it (`edit/region.rs`).
    pub select_partial: bool,
    /// Which parts of the status bar are shown, for a window that has no settings of the person's (`status_menu.rs`); a window that has them keeps the choice there.
    pub status_bar: crate::status_menu::StatusBarPrefs,
    /// The language the status bar names, and what it was read for (`status_bar.rs`).
    pub(crate) status_language: Option<(crate::status_bar::LanguageKey, String)>,
    /// The Select by Type dialog, while it is open (`select_by_type.rs`).
    pub select_by_type: Option<crate::select_by_type::SelectByTypeDialog>,
    /// The Protection dialog, while it is open (`protection_dialog.rs`).
    pub protection: Option<crate::protection_dialog::ProtectionDialog>,
    /// What the Insert tab keeps: the picture chooser and the dialogs of Link, Field and Symbol (`insert_picture.rs`).
    pub insert: crate::insert_picture::InsertState,
    /// What the window keeps of comments (`comments_ui.rs`): the comment being typed, the one that is open, and the filter. Not saved.
    pub comments: crate::comments_ui::CommentsUi,
    /// What Change Shape says of the shapes it left as they were (`arrange_change_shape`), and what Align says of the shapes their move locks held (`arrange_align`),
    /// put in the status bar once the command that made it has ended.
    pub change_note: Option<String>,
    /// What the engine said of the shapes a lock made a command pass over (`locked` with `says`), kept until the outermost command run
    /// has ended and then put in the status bar: a window command that wraps an engine one (`arrange.flip`, Delete, Cut) takes away, at its end, the notice its inner command set.
    pub lock_note: Option<String>,
    /// What the follow rules of the garden and panel said in the answer of a command that ran (`follow_notes`, `follow_notice.rs`), kept until the outermost command has ended and then put in
    /// the status bar, as the lock's words are.
    pub follow_note: Option<String>,
    /// The Repeat Plants card, while it is open (`garden_dialogs.rs`).
    pub repeat_plants: Option<crate::garden_dialogs::RepeatPlantsCard>,
    /// The question before Convert to Group breaks a shape from its master, while it is asked (`clipboard.rs`).
    pub break_master: Option<crate::clipboard::BreakMaster>,
    /// How deep `DiacraftApp::execute` is in commands that run commands (a window command and the engine commands it runs): the lock's words go in the status bar at 0.
    pub exec_depth: u32,
    /// The file dialog the log last said was open: the log says when one opens and when it closes.
    pub logged_file_dialog: Option<crate::file_dialog::FileDialog>,
    /// How much a Freeform stroke is smoothed before its curve is fitted, 0 to 1 (`window.freeformSmoothing`): the window's own setting, not saved. The specifications give no
    /// control for it (the Draw tab is the ink tab), so it is a window command, as the program-wide AutoConnect setting is.
    pub freeform_smoothing: f64,
    /// The windows part of the drawing when the window last showed its settings (`window_settings.rs`): a command that leaves another one (an undo of a box turned, a
    /// program's `window.settings.set`) has the window show the drawing's settings again. Compared by pointer.
    pub windows_seen: Option<Arc<diacraft_engine::doc::RawElement>>,
    /// The Developer tab is on (it is off until turned on).
    pub developer_tab: bool,
    /// Run in developer mode (File, Options, Advanced; `window.developerMode`), **for a window with no settings**, as `connection_min_gap` is: a window with a profile
    /// keeps it in `InterfacePrefs::developer_mode`. **Dialogs read it through `DiacraftApp::developer_mode`**, and it is set through `set_developer_mode`. Not the Developer tab's
    /// box (`developer_tab`): the two are separate settings.
    pub developer_mode: bool,
    /// The page the drawing area shows, by id.
    pub page: Option<u32>,
    /// The view of each page that has had one.
    pub views: HashMap<u32, View>,
    /// The File view, when it is open.
    pub backstage: Option<BackstagePage>,
    /// The place chosen on the Open page.
    pub open_place: OpenPlace,
    /// The tab of Home's Open section: Recent or Favorites.
    pub(crate) home_tab: crate::recent::ListTab,
    /// The first row of the Open page's list takes the keyboard focus in the next frame (Ctrl+O).
    pub recent_focus_first: bool,
    /// The list of recent drawings was read again since the File view opened: once each time it opens.
    pub recent_read: bool,
    /// The theme the window follows.
    pub theme: Theme,
    /// How many drawings this window has made, for their names (`Drawing1`, `Drawing2`).
    pub new_count: u32,
    /// Which drawing the window shows: it moves whenever a drawing replaces the open one. **A session that is opened starts its revision again from 1**, so a
    /// cache that is kept for a revision of the drawing (the scene's neighbours: the format view, the panes' tree, picture and answers) is kept for a
    /// generation and a revision.
    pub generation: u64,
    /// The drawing area's rectangle on the last frame it was drawn, rulers excluded.
    pub canvas_rect: Option<Rect>,
    /// The page whose tab was last scrolled into view in the row of page tabs.
    pub tab_scrolled_to: Option<u32>,
    /// What the drawing area drew in the last frame.
    pub report: CanvasReport,
    /// The pages' settings and scales read so far, for a generation and a revision (`canvas/page_drawing.rs`).
    pub(crate) page_reads: std::cell::RefCell<crate::canvas::page_drawing::PageReads>,
    /// The pictures of the pages: the render worker and the picture on the screen.
    pub pictures: Pictures,
    /// The tool, the selection and the drag in progress (`edit`).
    pub edit: EditState,
    /// The stencils the Shapes window lists and which one shows its masters.
    pub stencils: StencilState,
    /// What the formatting controls show of the selection, and the machine's fonts for the Font box (`format.rs`).
    pub format: crate::format::FormatState,
    /// The copy a copy or a cut asked to put on the system clipboard, until the frame that has egui's context takes it (`clipboard.rs`).
    pub(crate) system_copy: Option<crate::system_clipboard::SystemCopy>,
    /// Where the ribbon's body was drawn in the last frame: a press on it does not end the text box that is open (`edit/text.rs`).
    pub ribbon_body: Option<Rect>,
    /// The card of the folded ribbon group that is open: its id, and the number of the last pass that drew it (`ribbon/controls.rs`, `draw_fold`). It
    /// is open only while a pass draws it each time, so a card whose button is not drawn any more (another tab, a window with room for the group) is closed.
    pub fold_card: Option<(egui::Id, u64)>,
    /// The ribbon's KeyTips: whether their boxes show, and what was typed (`ribbon/keytips.rs`).
    pub(crate) keytips: crate::ribbon::keytips::KeyTips,
    /// The Print view's settings, its preview and the print under way (`print.rs`).
    pub print: crate::print::PrintState,
    /// What the page on view says of its setup, the Page Setup dialog and the Reorder Pages dialog (`page_setup.rs`).
    pub page_setup: crate::page_setup::PageSetupState,
    /// What the Design tab's galleries and Connectors menu show of the page on view (`ribbon/design.rs`).
    pub design: crate::ribbon::design::DesignState,
    /// The pictures of the Effects and Connectors tiles of the Variants menu (`ribbon/scheme_tiles.rs`).
    pub scheme_tiles: crate::ribbon::scheme_tiles::SchemeTiles,
    /// The tiles of the Backgrounds and Borders & Titles galleries, made the first time each menu opens (`page_design_ui.rs`).
    pub page_designs: crate::page_design_ui::Pictures,
    /// The Change Style gallery of the Org Chart tab.
    pub org_styles: crate::org_style_ui::Gallery,
    /// The tiles of the Change Family gallery of the Org Chart tab (`org_family_ui.rs`).
    pub org_families: crate::org_family_ui::Gallery,
    /// Change Style's **Apply Automatic Layouts to Shape Styles** (census): checked when the window opens, and kept for the window's life. **Provisional**: where
    /// the reference keeps the mark (the drawing or the program) was not read, so it is the window's own setting. A family chosen sends it as `orgchart.change_family`'s `layout`.
    pub org_auto_layout: bool,
    /// The Arrange Subordinates dialog of a position's right-click menu, while it is open (`org_family_ui.rs`).
    pub org_arrange: Option<crate::org_family_ui::ArrangeDialog>,
    /// The tiles of the Data Graphics gallery and the field chosen there (`data_graphic_ui.rs`).
    pub data_graphics: crate::data_graphic_ui::DataGraphicsState,
    /// What the Container Format tab shows of the selection (`container_ui.rs`).
    pub container: crate::container_ui::ContainerView,
    /// What the Cross-Functional Flowchart tab shows of the page and the selection (`swimlane_ui.rs`).
    pub swimlane: crate::swimlane_ui::SwimlaneView,
    /// The pictures of the tiles of the Cross-Functional Flowchart tab's Style gallery, made the first time its menu opens (`swimlane_ui.rs`).
    pub swimlane_pictures: crate::swimlane_ui::StylePictures,
    /// What the Org Chart tab shows of the drawing and the selection (`org_ui.rs`).
    pub org: crate::org_ui::OrgView,
    /// The tiles of the Callout gallery, made the first time its menu opens (`ribbon/callouts.rs`).
    pub callouts: crate::ribbon::callouts::CalloutsState,
    /// What the Quick Styles gallery shows of the first shape selected (`format_fx.rs`).
    pub quick: crate::format_fx::QuickState,
    /// What the row of page tabs is doing with the pointer: a tab being dragged, a name being typed (`page_tabs.rs`).
    pub tabs: crate::page_tabs::TabsState,
    /// The docking panes at the right of the drawing area (`panes.rs`).
    pub panes: crate::panes::PanesState,
    /// The External Data window: where it docks, whether it shows below the drawing, and the data sets it has seen (`external_data/`).
    pub(crate) external_data: crate::external_data::ExternalDataState,
    /// The Help pane: the places it has been, its search, and the topics the browser fetched (`help/mod.rs`).
    pub help: crate::help::HelpState,
    /// The stencil files the page is fetching and the command that waits for one (`stencil_host.rs`).
    pub stencil_files: crate::stencil_host::Fetching,
    /// The title bar's search box (`help/search.rs`).
    pub search: crate::help::SearchState,
    /// The Text dialog, while it is open (`text_dialog.rs`).
    pub text_dialog: Option<crate::text_dialog::TextDialog>,
    /// The Layer Properties and Assign to Layer dialogs, while they are open (`layers_dialog.rs`).
    pub layers: crate::layers_dialog::LayersState,
    /// The Define Shape Data dialog and the question a drop asks, while they are open (`shape_data.rs`).
    pub shape_data: crate::shape_data::DataState,
    /// The Automatic Link wizard and the question before a link takes another's place, while they are open (`link_data_wizard.rs`).
    pub link_data: crate::link_data_wizard::LinkDataState,
    /// Refresh Data, Configure Refresh, the trust question, the Refresh Conflicts pane's list and Select Matching Row, while they are open (`refresh_data.rs`, `configure_refresh.rs`, `refresh_conflicts.rs`).
    pub refresh: crate::refresh_data::RefreshState,
    /// The ShapeSheet windows: the tabs of the sheet area, where it docks, the view toggles and the focus (`sheet/`).
    pub sheet: crate::sheet::SheetState,
    /// The Snap & Glue dialog, while it is open (`snap_dialog.rs`).
    pub snap_dialog: Option<crate::snap_dialog::SnapDialog>,
    /// The Zoom dialog, while it is open (`zoom_dialog.rs`).
    pub zoom_dialog: Option<crate::zoom_dialog::ZoomDialog>,
    /// The Reports dialog, while it is open (`reports_dialog.rs`).
    pub reports_dialog: Option<crate::reports_dialog::ReportsDialog>,
    /// Compare Drawings: the dialog, the last comparison the Compare pane shows, and the threads of its choosers (`compare_ui.rs`).
    pub compare: crate::compare_ui::CompareUi,
    /// Quick Import and the Data Selector while one is open, the choosers of the files they read and the files used before (`data_file.rs`).
    pub(crate) data: crate::data_file::DataUi,
    /// What the Run Report step keeps for the session: the format, the separator, the pages and the folder last written to (`reports_run.rs`).
    pub report_run: crate::reports_run::Choices,
    /// The Ruler & Grid dialog, while it is open (`ruler_grid_dialog.rs`).
    pub ruler_grid: Option<crate::ruler_grid_dialog::RulerGridDialog>,
    /// The Offset dialog, while it is open (`operations_dialog.rs`).
    pub offset_dialog: Option<crate::operations_dialog::OffsetDialog>,
    /// The Fit Curve dialog, while it is open (`operations_dialog.rs`).
    pub fit_dialog: Option<crate::operations_dialog::FitCurveDialog>,
    /// The Configure Layout and Spacing Options dialogs, and the page breaks last read (`relayout_ui.rs`).
    pub relayout: crate::relayout_ui::RelayoutState,
    /// The Third-party licences window, while it is open (`licenses.rs`).
    pub licenses: Option<crate::licenses::LicensesWindow>,
    /// The Find or Replace dialog, while it is open, and the searches it keeps (`find_dialog.rs`).
    pub find: crate::find_dialog::FindState,
    /// The engine's answers to whether each shape operation can run on the shapes selected (`operations.rs`).
    pub shape_ops: crate::operations::OpsState,
    /// What the engine said of the edges of the shapes selected, for the keys and rows that double and halve connection points (`edit/conn_edges.rs`).
    pub points: crate::edit::PointsView,
    /// What the last doubling or halving says, put in the status bar once the window command that made it has ended (`DiacraftApp::execute`).
    pub points_note: Option<String>,
    /// The least distance between the points a doubling makes, in paper inches (File, Options, Advanced; `window.connectionMinGap`), **for a window with no settings**: a window with
    /// a profile keeps it in `InterfacePrefs::connection_min_gap` and never reads this. Read and written only through `DiacraftApp::connection_min_gap` and `set_connection_min_gap`,
    /// and not in a drawing.
    pub connection_min_gap: f64,
    /// Show New screen on launch (File, Options, Advanced; `window.newScreenOnLaunch`), **for a window with no settings**, as `connection_min_gap` is: a window with a profile keeps
    /// it in `InterfacePrefs::new_screen_on_launch`.
    pub new_screen_on_launch: bool,
    /// Collapse the Search box by default, **for a window with no settings**, as `connection_min_gap` is: a window with a profile keeps it in
    /// `InterfacePrefs::collapse_search`. Read and written only through `DiacraftApp::search_collapsed` and `set_search_collapsed`.
    pub collapse_search: bool,
    /// The ScreenTip style, Show other ScreenTips and Show shortcut keys in ScreenTips, **for a window with no settings**, as `connection_min_gap` is: a window with a
    /// profile keeps them in `InterfacePrefs`. Read and written only through `DiacraftApp::screentip_style`, `other_tips` and `tip_keys` and their setters (`help/tips.rs`).
    pub(crate) screentip_style: crate::help::ScreenTipStyle,
    pub(crate) other_tips_off: bool,
    pub(crate) tip_keys_off: bool,
    /// The key that shows KeyTips on a Mac (File, Options, Advanced; `window.macKeyTips`), **for a window with no settings**, as `connection_min_gap` is: a window with a profile keeps
    /// it in `InterfacePrefs::mac_keytips`.
    pub(crate) mac_keytips: crate::ribbon::keytips::MacKeyTips,
    /// The Options dialog, while it is open (`options_dialog.rs`).
    pub options_dialog: Option<crate::options_dialog::OptionsDialog>,
    pub doc_properties: Option<crate::doc_properties::DocProperties>,
    /// The Info page of the File view: the summary fields as typed.
    pub info: crate::doc_properties::InfoPage,
    /// The heading of the File > New page on view, and the templates it lists (`new_page.rs`).
    pub new_page: crate::new_page::NewPageState,
    /// The splash popup or the About panel, while it is up (`splash.rs`).
    pub splash: Option<crate::splash::Splash>,
    /// The page's colour palette, read for a drawing, a revision and a page (`ribbon/palette.rs`).
    pub palette: Option<((u64, u64, u32), Arc<crate::ribbon::palette::PaletteView>)>,
    /// The Recent Colors of the palettes, newest first and ten at most: kept while the window is open.
    pub recent_colours: Vec<diacraft_engine::formatting::Rgb>,
    /// The Colors dialog (More Colors...), while it is open (`colors_dialog.rs`).
    pub colors_dialog: Option<crate::colors_dialog::ColorsDialog>,
    /// The New Theme Colors or Edit Theme Colors dialog, while it is open (`theme_colours_dialog.rs`).
    pub theme_colours: Option<crate::theme_colours_dialog::ThemeColoursDialog>,
    /// The Edit Item dialog of a data graphic, while it is open (`data_graphic_item_ui.rs`).
    pub data_graphic_item: Option<crate::data_graphic_item_ui::DataGraphicItemDialog>,
    /// The Edit Data Graphic or New Data Graphic dialog, while it is open (`data_graphic_edit_ui.rs`).
    pub data_graphic_edit: Option<crate::data_graphic_edit_ui::DataGraphicEditDialog>,
    /// The Configure Callout dialog of a data callout, while it is open (`callout_fields_ui.rs`).
    pub callout_fields: Option<crate::callout_fields_ui::CalloutFieldsDialog>,
    /// The Calendar, Gantt Chart or Timeline dialog of a Schedule stencil's shape, while it is open (`schedule_dialogs.rs`).
    pub schedule_dialog: Option<crate::schedule_dialogs::ScheduleDialog>,
    /// The theme or variant shown on the page while a tile is under the pointer (`theme_preview.rs`).
    pub theme_preview: crate::theme_preview::ThemePreview,
    /// Presentation Mode, while it is on (`presentation.rs`).
    pub(crate) presentation: Option<crate::presentation::Presentation>,
    /// What the window asks of the system on its next pass for Presentation Mode: full screen as it starts, the window as it was as it ends (`presentation.rs`).
    pub(crate) presentation_ask: Option<crate::presentation::Ask>,
}

/// What the minimised strip's menu remembers of its list of open stencils while it is open. The list keeps the height it had when the menu opened, as far as its rows reach, so that the
/// rows under it and the submenus anchored to them keep their places while a stencil opens or closes; and a row that was not in the last frame is scrolled to.
#[derive(Clone, Debug, Default)]
pub struct StripList {
    /// The height of the rows at the first frame the menu was drawn.
    pub height: f32,
    /// The ids of the stencils that had a row in the last frame.
    pub rows: Vec<String>,
}

/// What the Shapes window remembers.
#[derive(Default)]
pub struct StencilState {
    /// The engine's `stencil.list`, read when the window first needs it and again when the stencils opened change.
    pub list: Option<Arc<Vec<StencilInfo>>>,
    /// The built-in stencils that were not open when `list` was read (`stencil.list`'s `available`): More Shapes offers them, and a choice opens one.
    pub available: Arc<Vec<AvailableStencil>>,
    /// The stencils that were open when `list` was read: the built-in ones that were (they change with a template), then the stencil files
    /// opened. A different set is a list to read again.
    pub listed_for: Vec<String>,
    /// The list was given (`with_stencil_list`) and is not read from the engine.
    pub fixed: bool,
    /// The id of the stencil whose masters show; the first when none is chosen.
    pub current: Option<String>,
    /// Local master-name filter, bounded to 128 Unicode characters by the shared UI/API setter.
    pub filter: String,
    /// The actual selected stencil when this filter was last synchronized (including fallback).
    pub filter_stencil: Option<String>,
    /// Focus from the last drawn filter, needed because egui drops it before an Escape frame.
    pub filter_focus: Option<egui::Id>,
    /// The filter owns this frame's keyboard, including the Escape that leaves it.
    pub filter_keys_held: bool,
    /// Reset the one gallery scroll state when the query or stencil changes.
    pub reset_scroll: bool,
    /// The figures read from masters' outlines, by [`crate::stencils::MasterInfo::key`] (`None`: the engine could not give one). Held within a number and a number of bytes
    /// (`stencils::cache`): a master looked at long ago is read again when it comes back into view.
    pub figures: Figures,
    /// The pictures of masters' icons, by the same key (`None`: the icon is not one the window reads), held the same way.
    pub icons: Icons,
    /// The files the window opened stencils from, by the stencil's id: what is opened again in a drawing that is read from a file (the session is a new one then). A figure is not drawn
    /// from the file again: the session that draws it takes the model the window's session holds.
    /// With the scope each was opened in (`diacraft_engine::file_access`): a stencil a request opened is read again under that request's roots, and one the person opened under none.
    pub files: Vec<(String, PathBuf, diacraft_engine::file_access::ScopeHandle)>,
    /// The sessions the figures of stencils are drawn in, by the stencil's id (`None`: it could not be opened). Each holds its stencil's model, shared with the window's session (a bundled one; a stencil file),
    /// so they are let go when the stencils opened change or a drawing replaces the old one ([`StencilState::forget_scratch`]).
    pub scratch: HashMap<String, Option<Scratch>>,
    /// The bundled stencils (by id) that the window's session does not hold, whose bytes were read for their tiles while a read held the budget and were refused room: **not asked for again until
    /// no read holds the budget** (a stencil past the room it is given beside a read that runs was parsed on the window's thread for every tile in every frame).
    pub deferred: HashSet<String>,
    /// The bundled stencils (by id) whose files could not be read for the tiles of a search result: **not read again** until the stencils opened change.
    pub unreadable: HashSet<String>,
    /// How many times a session was made to draw a stencil's tiles (`Scratch::open_file` and `Scratch::open_bundled` take the model the window has): the work that a frame must not repeat
    /// (for a test and `ui.inspect`).
    pub scratch_opens: usize,
    /// The chooser of the stencil file: the desktop app's native dialog (`with_stencil_picker`).
    pub picker: Option<FilePicker>,
    /// The dialog on its thread, until it answers.
    pub pick: Option<Receiver<Option<PathBuf>>>,
    /// A command asked for the chooser: the next frame shows it.
    pub want_dialog: bool,
    /// The results of the last search for shapes (`shapes.search`), kept as the stencil `search` until the box is cleared or another search is made.
    pub search: Option<crate::stencils::Found>,
    /// Whether a search takes any of the words (OR) and not all of them (AND, the default).
    pub search_any: bool,
    /// The stencil that was shown when the search began: where clearing the search goes back to.
    pub before_search: Option<String>,
    /// Where the Quick Shapes group and the rest of the masters stood in the last frame, for a master that is dragged across the divider.
    pub zones: Option<Zones>,
    /// The order the person gave the stencils in the title list (`stencils/stack.rs`); empty while they have given none. The window's own: no
    /// drawing and no stencil file holds it.
    pub order: Vec<String>,
    /// The order of More Shapes' stencils taken when the menu opened (`stencils::tree::Tree::order`): while the menu stays open after a choice its rows keep their places
    /// `None` while it is closed. The window's own, never kept.
    pub more_order: Option<Vec<String>>,
    /// The list of open stencils at the top of the minimised strip's More Shapes menu, as the menu opened and as the last frame drew it (`StripList`). `None` while the menu is closed.
    /// The window's own, never kept.
    pub strip_list: Option<StripList>,
    /// The pane's own look and keyboard (`shapes_window.rs`).
    pub pane: crate::shapes_window::PaneState,
}

/// The two parts of a stencil's gallery, in points on the screen, and where each tile of the Quick Shapes group stood.
#[derive(Clone, Debug, PartialEq)]
pub struct Zones {
    /// The id of the stencil the gallery shows.
    pub stencil: String,
    /// Above the divider: the Quick Shapes group.
    pub quick: egui::Rect,
    /// Below it: the other masters.
    pub rest: egui::Rect,
    /// Each tile of the group, in order.
    pub tiles: Vec<egui::Rect>,
}

impl StencilState {
    /// Forgets the list that was read, so that the next frame reads it again: a new drawing has the stencils its template opened.
    pub fn forget_list(&mut self) {
        if !self.fixed {
            self.list = None;
            self.listed_for.clear();
        }
    }

    /// Forgets what was read of the stencils opened, so that the next frame reads it again.
    pub fn forget_opened(&mut self) {
        if !self.fixed {
            self.list = None;
            self.listed_for.clear();
        }
        self.figures.retain(|key| !key.contains('\u{1}'));
        self.icons.clear();
        self.forget_scratch();
    }

    /// Lets go of the sessions the figures of stencils are drawn in, and of what was put off for them: a drawing that replaced the old one has closed stencils they hold the models of, and a
    /// session made for a figure asked for later takes the model the window has then. The figures read stay: a master does not change.
    pub fn forget_scratch(&mut self) {
        self.scratch.clear();
        self.deferred.clear();
        self.unreadable.clear();
    }
}

/// What the drawing area drew in a frame: for tests and for `ui.inspect`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CanvasReport {
    /// The page's rectangle on the screen, in points.
    pub page: Option<Rect>,
    /// How many grid lines were drawn, across and down.
    pub grid_lines: (usize, usize),
    /// The grid drawn on each axis (`[x, y]`): its finest lines, how many make a major and which gray each takes; `None` on an axis
    /// with no line, or with the grid off.
    pub grid: [Option<diacraft_engine::snap::GridLook>; 2],
    /// Whether the rulers were drawn.
    pub rulers: bool,
    /// How many page break lines were drawn, across the page and down it.
    pub page_breaks: (usize, usize),
    /// The picture of the page that was laid over the grid, if there was one.
    pub picture: Option<PictureReport>,
    /// The picture is the preview of a theme or a variant under the pointer, drawn from a copy of the drawing (`theme_preview.rs`), and not the page's own.
    pub preview: bool,
}

/// The picture of a page, as the last frame laid it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PictureReport {
    /// Its size in pixels.
    pub size: [usize; 2],
    /// How many of its pixels are not clear.
    pub lit: usize,
    /// It was drawn within the short limits of a view that was moving, and is to be drawn again at rest.
    pub rough: bool,
}

/// The View tab's toggles a new drawing starts with (what a drawing with no windows part shows): the grid and the rulers on
/// (on for a new drawing), the guides on, the connection points off. The engine's
/// ([`diacraft_engine::view::NEW_DRAWING`]); a drawing that holds a windows part shows its own (`window_settings.rs`).
pub const NEW_DRAWING_VIEW: crate::window_settings::ViewSettings = crate::window_settings::NEW_DRAWING;

impl Default for UiState {
    fn default() -> Self {
        UiState {
            tab: FIRST_TAB.to_owned(),
            ribbon_collapsed: false,
            shapes_collapsed: false,
            show_grid: NEW_DRAWING_VIEW.grid,
            scaling: 1.0,
            show_rulers: NEW_DRAWING_VIEW.rulers,
            show_guides: NEW_DRAWING_VIEW.guides,
            show_connection_points: NEW_DRAWING_VIEW.connection_points,
            enable_autoconnect: true,
            select_partial: false,
            status_bar: crate::status_menu::StatusBarPrefs::default(),
            status_language: None,
            select_by_type: None,
            protection: None,
            insert: crate::insert_picture::InsertState::default(),
            comments: crate::comments_ui::CommentsUi::default(),
            change_note: None,
            lock_note: None,
            follow_note: None,
            repeat_plants: None,
            break_master: None,
            exec_depth: 0,
            logged_file_dialog: None,
            freeform_smoothing: diacraft_engine::draw::pen::DEFAULT_SMOOTHING,
            windows_seen: None,
            developer_tab: false,
            developer_mode: false,
            page: None,
            views: HashMap::new(),
            backstage: None,
            open_place: OpenPlace::Recent,
            home_tab: crate::recent::ListTab::Recent,
            recent_focus_first: false,
            recent_read: false,
            theme: Theme::Light,
            new_count: 0,
            generation: 0,
            canvas_rect: None,
            tab_scrolled_to: None,
            report: CanvasReport::default(),
            page_reads: Default::default(),
            pictures: Pictures::new(),
            edit: EditState::default(),
            stencils: StencilState::default(),
            format: crate::format::FormatState::default(),
            system_copy: None,
            ribbon_body: None,
            fold_card: None,
            keytips: crate::ribbon::keytips::KeyTips::default(),
            print: crate::print::PrintState::default(),
            page_setup: crate::page_setup::PageSetupState::default(),
            design: crate::ribbon::design::DesignState::default(),
            scheme_tiles: crate::ribbon::scheme_tiles::SchemeTiles::default(),
            page_designs: crate::page_design_ui::Pictures::default(),
            org_styles: crate::org_style_ui::Gallery::default(),
            org_families: crate::org_family_ui::Gallery::default(),
            org_auto_layout: true,
            org_arrange: None,
            data_graphics: crate::data_graphic_ui::DataGraphicsState::default(),
            container: crate::container_ui::ContainerView::default(),
            swimlane: crate::swimlane_ui::SwimlaneView::default(),
            swimlane_pictures: crate::swimlane_ui::StylePictures::default(),
            org: crate::org_ui::OrgView::default(),
            callouts: crate::ribbon::callouts::CalloutsState::default(),
            quick: crate::format_fx::QuickState::default(),
            tabs: crate::page_tabs::TabsState::default(),
            panes: crate::panes::PanesState::default(),
            external_data: Default::default(),
            help: crate::help::HelpState::default(),
            stencil_files: crate::stencil_host::Fetching::default(),
            search: crate::help::SearchState::default(),
            text_dialog: None,
            layers: Default::default(),
            shape_data: Default::default(),
            link_data: Default::default(),
            refresh: Default::default(),
            sheet: Default::default(),
            snap_dialog: None,
            zoom_dialog: None,
            reports_dialog: None,
            compare: crate::compare_ui::CompareUi::default(),
            data: Default::default(),
            report_run: Default::default(),
            ruler_grid: None,
            offset_dialog: None,
            fit_dialog: None,
            relayout: crate::relayout_ui::RelayoutState::default(),
            licenses: None,
            find: Default::default(),
            shape_ops: Default::default(),
            points: Default::default(),
            points_note: None,
            connection_min_gap: diacraft_engine::draw::conn_points::DEFAULT_MIN_GAP,
            new_screen_on_launch: false,
            collapse_search: false,
            screentip_style: Default::default(),
            other_tips_off: false,
            tip_keys_off: false,
            mac_keytips: Default::default(),
            options_dialog: None,
            doc_properties: None,
            info: crate::doc_properties::InfoPage::default(),
            new_page: Default::default(),
            splash: None,
            palette: None,
            recent_colours: Vec::new(),
            colors_dialog: None,
            theme_colours: None,
            data_graphic_item: None,
            data_graphic_edit: None,
            callout_fields: None,
            schedule_dialog: None,
            theme_preview: crate::theme_preview::ThemePreview::new(),
            presentation: None,
            presentation_ask: None,
        }
    }
}
