//! The window's settings: its type of `config.toml`, and how the window holds, saves and tells of the profile.
//!
//! **One store, behind the engine's [`Profile`].** The window holds a `Profile<WindowPrefs>`: on the desktop craft-settings keeps `config.toml` in the platform's config
//! folder, in the browser the same text is a `localStorage` key behind a [`PrefsHost`] (`apps/diacraft-web/src/web_prefs.rs`), and in a test it is in memory (`Profile::in_memory`);
//! the rest of the window is the same code on all three. The window saves what changed after a quiet period (the engine's `tick`, once a frame, which also asks for the frame
//! that saves an idle window) and when it closes. A program that drives the window changes the same settings through the engine's commands and the profile's `update`,
//! each change named.
//!
//! **Room for the other designs' keys.** [`WindowPrefs`] holds the engine's sections (`[proofing]`, `[autocorrect]`, `[language]`: the command line and the MCP server read the
//! same ones) and the window's own, which are fields of [`InterfacePrefs`] (`[interface]`) and of sections beside it: CPDOUBLE's minimum distance is one
//! (`connection_min_gap`), the Shapes window's tips another (`shapes_window_tips`), the number of recent drawings a third (`recent_count`), whether the start shows Home a fourth (`new_screen_on_launch`), the key that shows KeyTips on a Mac a fifth (`mac_keytips`), the parts the status bar shows a table of them (`[interface.status_bar]`, `status_menu.rs`), the version last started a seventh (`last_seen_version`, `help/update.rs`), Run in developer mode an eighth (`developer_mode`) and the files the Data Selector offers again a ninth (`data_files`, `data_file.rs`). The ribbon reads `display_language`. The region and the other tip and search settings (`screentip_style`, `other_tips`,
//! `tip_keys`, `collapse_search`, `recent_search`) each add their fields there, with `#[serde(default)]` and a default, and change nothing in the
//! store. A key a build does not know stays in the file.

use diacraft_engine::draw::conn_points::{DEFAULT_MIN_GAP, MAX_MIN_GAP, MIN_MIN_GAP};
pub use diacraft_engine::prefs::{
    Change, Edit, FileHost, FileKind, FileName, LocaleSource, MemoryHost, PrefsError, PrefsHost, Profile, ProfileChange, Report, Tick, changes_json,
};
use diacraft_engine::prefs::{EnginePrefs, Prefs, SCHEMA_VERSION, Settings};
use diacraft_units::Unit;
use serde::{Deserialize, Serialize};

use crate::app::DiacraftApp;
use crate::external_data::DataDock;
use crate::help::ScreenTipStyle;
use crate::measure::length_text;
use crate::ribbon::keytips::MacKeyTips;

/// What the window keeps in `config.toml`: the engine's sections and its own.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WindowPrefs {
    /// `[proofing]`, `[autocorrect]` and `[language]`, as the command line and the MCP server read them.
    #[serde(flatten)]
    pub engine: EnginePrefs,
    /// `[interface]`: the window's own settings.
    pub interface: InterfacePrefs,
}

/// The minutes between recovery copies at first (File, Options, Save; lists AutoRecover's census value, every 10 minutes).
pub const DEFAULT_RECOVERY_MINUTES: u16 = 10;

/// The most minutes between recovery copies: the Save page's box takes 1 to this, and the command 0 (no copies) to this (0 to 120).
pub const MOST_RECOVERY_MINUTES: u16 = 120;

/// `[interface]`: the settings of the window that are not the engine's. Fields are added here by the designs that need them (see the module).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct InterfacePrefs {
    /// Interface locale, or "auto" to use the system language. English by default. This is separate from the drawing's text language.
    pub display_language: String,
    /// The least distance between the points a doubling of connection points makes, in paper inches, from [`MIN_MIN_GAP`] to [`MAX_MIN_GAP`] (File, Options, Advanced;  `window.connectionMinGap`).
    /// A file that has none reads the default, 3 mm.
    pub connection_min_gap: f64,
    /// Show Shapes window ScreenTips (File, Options, Advanced; `window.shapesTips`): a master's tile shows its name in a tooltip. A file that has none
    /// reads the default, on.
    pub shapes_window_tips: bool,
    /// Show this number of Recent Documents (File, Options, Advanced; `window.recentNumber`): how many recent drawings the list keeps, 0 to
    /// [`crate::recent_menu::MOST_RECENT_COUNT`]; 0 keeps none, and the favourites stay. A file that has none reads the default, 50.
    pub recent_count: u32,
    /// Show New screen on launch (File, Options, Advanced; `window.newScreenOnLaunch`): the next start shows the File view on Home, with the new blank drawing behind it.
    /// A file that has none reads the default, off.
    pub new_screen_on_launch: bool,
    /// Show KeyTips with, on a Mac (File, Options, Advanced; `window.macKeyTips`; keyboard shortcuts): `off`, `option` or `shift_option`. A file that
    /// has none reads the default, off. A word it does not know is off, and said.
    pub mac_keytips: String,
    /// Save AutoRecover information every this many minutes (File, Options, Save; `window.recoveryInterval`): how often the desktop program writes a recovery copy of a drawing with
    /// unsaved changes, 0 to [`MOST_RECOVERY_MINUTES`]; 0 writes none (the Save page's box is clear). A file that has none reads the default, ten. The browser writes none.
    pub recovery_minutes: u16,
    /// `[interface.status_bar]`: which items of Customize Status Bar are ticked (a right click on the bar; `window.statusBar`). A file that has none of a key
    /// reads that item's first-run state: ticked, but for Pan & Zoom Window.
    pub status_bar: crate::status_menu::StatusBarPrefs,
    /// The newest version of DiaCraft whose window this person has started (`help/update.rs`), as `0.2.7`, or empty before the first: the start of a
    /// newer one says so once. A file that has none reads the default, empty.
    pub last_seen_version: String,
    /// The commands last run from the title bar's search box, newest first: ids of controls and commands, at most five, each at most 64 bytes.
    /// A file that has none reads none, and an id the window no longer knows is dropped when it is read.
    pub recent_search: Vec<String>,
    /// The files the Data Selector and Quick Import offer again from the arrow of their path box (`data_file.rs`): the files imported before, newest first, at most ten, as typed
    /// or chosen. A file that no longer exists stays. A file that has none reads none, and an entry that is empty, too long, repeated or past the tenth is dropped when it is read. The
    /// desktop program keeps and reads the list; the browser keeps the files of its own run only and writes none.
    pub data_files: Vec<String>,
    /// Collapse the Search box by default (File, Options, General): the title bar's search box shrinks to a magnifier. A file that has none reads
    /// the default, off. Read and written through [`DiacraftApp::search_collapsed`] and [`DiacraftApp::set_search_collapsed`].
    pub collapse_search: bool,
    /// The ScreenTip style (File, Options, General; `window.screentipStyle`): `descriptions`, `names` or `none`. A file that has none reads
    /// the default, `descriptions`. A word it does not know is `descriptions`, and said.
    pub screentip_style: String,
    /// Show other ScreenTips (File, Options, Advanced; `window.otherTips`): the tips that neither the ScreenTip style nor Show Shapes window ScreenTips governs. A
    /// file that has none reads the default, on.
    pub other_tips: bool,
    /// Show shortcut keys in ScreenTips (File, Options, Advanced; `window.tipKeys`): a tip's title says its key. A file that has none reads the default, on.
    pub tip_keys: bool,
    /// Where the External Data window was docked last (its header menu, `window.externalData`): `bottom`, below the drawing, or `right`, a pane of the right dock. A
    /// new window docks it there. A file that has none reads the default, `bottom`. A word it does not know is `bottom`, and said.
    pub external_data_dock: String,
    /// Run in developer mode (File, Options, Advanced; `window.developerMode`): the program's own setting, never written into a drawing. A file that has none reads the
    /// default, off. Read and written through [`DiacraftApp::developer_mode`] and [`DiacraftApp::set_developer_mode`].
    pub developer_mode: bool,
}

impl Default for InterfacePrefs {
    fn default() -> InterfacePrefs {
        InterfacePrefs {
            display_language: "en".to_owned(),
            connection_min_gap: DEFAULT_MIN_GAP,
            shapes_window_tips: true,
            recent_count: crate::recent_menu::DEFAULT_RECENT_COUNT,
            new_screen_on_launch: false,
            mac_keytips: MacKeyTips::default().word().to_owned(),
            recovery_minutes: DEFAULT_RECOVERY_MINUTES,
            status_bar: crate::status_menu::StatusBarPrefs::default(),
            last_seen_version: String::new(),
            recent_search: Vec::new(),
            data_files: Vec::new(),
            collapse_search: false,
            screentip_style: ScreenTipStyle::default().word().to_owned(),
            other_tips: true,
            tip_keys: true,
            external_data_dock: DataDock::default().word().to_owned(),
            developer_mode: false,
        }
    }
}

impl InterfacePrefs {
    /// Brings every value into range, and says, in words for the person, what it changed: nothing for values in range.
    fn bring_into_range(&mut self) -> Vec<String> {
        let mut notes = Vec::new();
        if self.recovery_minutes > MOST_RECOVERY_MINUTES {
            self.recovery_minutes = MOST_RECOVERY_MINUTES;
            notes.push(format!("the AutoRecover interval was more than {MOST_RECOVERY_MINUTES} minutes; it is {MOST_RECOVERY_MINUTES} now"));
        }
        if !crate::localization::names_a_language(&self.display_language) {
            notes.push(
                "the language of the window's words (interface.display_language) was not en, auto or a language code such as de or pt-BR; it is en now".to_owned(),
            );
            self.display_language = "en".to_owned();
        }
        let min_gap = bounded_min_gap(self.connection_min_gap);
        if min_gap != self.connection_min_gap {
            self.connection_min_gap = min_gap;
            notes.push(format!(
                "the minimum distance between doubled connection points (interface.connection_min_gap) was not a distance {}; it is {} now",
                crate::edit::min_gap_range(),
                length_text(min_gap, Unit::Millimetre)
            ));
        }
        let most = crate::recent_menu::MOST_RECENT_COUNT;
        if self.recent_count > most {
            notes.push(format!(
                "the number of recent drawings (interface.recent_count) was {}, more than the {most} the list keeps; it is {most} now",
                self.recent_count
            ));
            self.recent_count = most;
        }
        if MacKeyTips::from_word(&self.mac_keytips).is_none() {
            let [off, option, shift_option] = MacKeyTips::WORDS;
            notes.push(format!(
                "the key that shows KeyTips on a Mac (interface.mac_keytips) was not {off}, {option} or {shift_option}; it is {off} now"
            ));
            self.mac_keytips = off.to_owned();
        }
        if !self.last_seen_version.is_empty() && crate::help::update::version_of(&self.last_seen_version).is_none() {
            notes.push("the version of DiaCraft last started (interface.last_seen_version) was not a version; it is forgotten".to_owned());
            self.last_seen_version.clear();
        }
        if ScreenTipStyle::from_word(&self.screentip_style).is_none() {
            let [descriptions, names, none] = ScreenTipStyle::ALL.map(ScreenTipStyle::word);
            notes
                .push(format!("the ScreenTip style (interface.screentip_style) was not {descriptions}, {names} or {none}; it is {descriptions} now"));
            self.screentip_style = descriptions.to_owned();
        }
        let files = crate::data_file::tidy_files(&self.data_files);
        if files != self.data_files {
            notes.push(format!(
                "the files the Data Selector offers again (interface.data_files) held entries that are empty, too long, repeated or past the {} it keeps; they are dropped",
                crate::data_file::MOST_RECENT
            ));
            self.data_files = files;
        }
        if DataDock::from_word(&self.external_data_dock).is_none() {
            let (bottom, right) = (DataDock::Bottom.word(), DataDock::Right.word());
            notes.push(format!(
                "the place of the External Data window (interface.external_data_dock) was not {bottom} or {right}; it is {bottom} now"
            ));
            self.external_data_dock = bottom.to_owned();
        }
        notes
    }
}

/// `inches` as a minimum distance the setting takes: the nearest end of the range for a number outside it, and the default for one that is no number (a file may say `nan`).
fn bounded_min_gap(inches: f64) -> f64 {
    if inches.is_finite() { inches.clamp(MIN_MIN_GAP, MAX_MIN_GAP) } else { DEFAULT_MIN_GAP }
}

impl Settings for WindowPrefs {
    const APP_ID: &'static str = EnginePrefs::APP_ID;
    const SCHEMA_VERSION: u32 = SCHEMA_VERSION;
}

impl Prefs for WindowPrefs {
    fn engine(&self) -> &EnginePrefs {
        &self.engine
    }

    fn engine_mut(&mut self) -> &mut EnginePrefs {
        &mut self.engine
    }

    fn sanitize(&mut self) -> Vec<String> {
        // The engine's sections are brought into range here, and then the window's own: a field of the window's that needs a bound adds its check to `InterfacePrefs`.
        let mut notes = self.engine.bring_into_range();
        notes.extend(self.interface.bring_into_range());
        notes
    }
}

impl DiacraftApp {
    /// Gives the window its settings: it saves what changes, and when it closes. The program that opens the profile tells the person what its [`Report`] says
    /// (`with_notice`), once. The session works by the settings it holds a copy of (Apply Theme to New Shapes).
    #[must_use]
    pub fn with_prefs(mut self, profile: Profile<WindowPrefs>) -> DiacraftApp {
        self.session.set_apply_theme_to_new_shapes(profile.get().engine.themes.apply_to_new_shapes);
        self.ui.data.recent = crate::data_file::Recent::from_stored(&profile.get().interface.data_files);
        self.prefs = Some(profile);
        self
    }

    /// The window's settings, when it has them.
    pub fn prefs(&self) -> Option<&Profile<WindowPrefs>> {
        self.prefs.as_ref()
    }

    /// The window's settings, to change. A change is named by what [`Profile::update`] returns.
    pub fn prefs_mut(&mut self) -> Option<&mut Profile<WindowPrefs>> {
        self.prefs.as_mut()
    }

    /// Whether the title bar's search box is collapsed to a magnifier (`InterfacePrefs::collapse_search`).
    pub fn search_collapsed(&self) -> bool {
        self.prefs().map_or(self.ui.collapse_search, |profile| profile.get().interface.collapse_search)
    }

    /// Collapses the search box to a magnifier or shows it whole, and keeps the choice with the person's settings.
    pub fn set_search_collapsed(&mut self, collapsed: bool) {
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.collapse_search = collapsed);
            }
            None => self.ui.collapse_search = collapsed,
        }
    }

    /// Whether Run in developer mode is on (`InterfacePrefs::developer_mode`): the person's setting, or this window's own for a window with no settings. A dialog that has a
    /// developer's part asks this.
    pub fn developer_mode(&self) -> bool {
        self.prefs().map_or(self.ui.developer_mode, |profile| profile.get().interface.developer_mode)
    }

    /// Turns Run in developer mode on or off, and keeps the choice with the person's settings.
    pub fn set_developer_mode(&mut self, on: bool) {
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.developer_mode = on);
            }
            None => self.ui.developer_mode = on,
        }
    }

    /// Puts into the profile what a command changed of the settings the session holds a copy of (`theme.apply_to_new_shapes`), so that it is saved.
    fn keep_session_settings(&mut self) {
        let on = self.session.apply_theme_to_new_shapes();
        if let Some(profile) = self.prefs.as_mut()
            && profile.get().engine.themes.apply_to_new_shapes != on
        {
            profile.update(|p| p.engine.themes.apply_to_new_shapes = on);
        }
    }

    /// Keeps the files the Data Selector and Quick Import offer again with the person's settings (`InterfacePrefs::data_files`), so that the next run offers them. The browser keeps them for
    /// its run only and writes none.
    pub(crate) fn keep_data_files(&mut self) {
        if self.has_file_host() {
            return;
        }
        let files = self.ui.data.recent.paths().to_vec();
        if let Some(profile) = self.prefs.as_mut()
            && profile.get().interface.data_files != files
        {
            profile.update(|prefs| prefs.interface.data_files = files);
        }
    }

    /// Saves what has waited out its quiet period, asks for the frame that saves what is still waiting, and tells the person what the profile has to say: a file that was
    /// broken while the window ran and moved aside, a save that failed (once).
    pub(crate) fn advance_prefs(&mut self, ctx: &egui::Context) {
        self.keep_session_settings();
        // The list of recent drawings: written at most once a second, and at once after Remove from list. Its words name no path of the list.
        let recent = self.recent.tick();
        if let Some(wait) = recent.next_in {
            ctx.request_repaint_after(wait);
        }
        let mut notes = self.recent.take_notes();
        if let Some(failed) = recent.failed {
            notes.push(format!("DiaCraft could not save its list of recent drawings: {failed}"));
        }
        if let Some(profile) = self.prefs.as_mut() {
            let tick = profile.tick();
            if let Some(wait) = tick.next_in {
                ctx.request_repaint_after(wait);
            }
            notes.extend(profile.take_notes());
            if let Some(failed) = tick.failed {
                notes.push(format!("DiaCraft could not save its settings: {failed}"));
            }
        }
        if !notes.is_empty() {
            self.set_notice(&notes.join("; "));
        }
    }

    /// Saves the settings now, as the window closes. A profile that is read-only was told of when it opened and is not told of again.
    pub(crate) fn flush_prefs(&mut self) {
        self.keep_session_settings();
        if let Err(e) = self.recent.flush() {
            log::warn!("the list of recent drawings was not saved when the window closed: {e}");
        }
        if let Some(profile) = self.prefs.as_mut()
            && let Err(e) = profile.flush()
        {
            log::warn!("the settings were not saved when the window closed: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use std::sync::Arc;

    use diacraft_engine::Session;

    use super::*;

    #[test]
    fn collapse_search_is_off_unless_set_and_is_kept_with_the_settings() {
        assert!(!InterfacePrefs::default().collapse_search);
        let host = Arc::new(MemoryHost::default());
        host.set_config("[interface]\nrecent_count = 3\n");
        let open = || Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None)).0;
        let mut app = DiacraftApp::new(Session::new(), None).with_prefs(open());
        assert!(!app.search_collapsed(), "a file with no key reads off");
        app.set_search_collapsed(true);
        assert!(app.search_collapsed());
        app.flush_prefs();
        assert!(host.config_text().unwrap().contains("collapse_search = true"));
        assert!(DiacraftApp::new(Session::new(), None).with_prefs(open()).search_collapsed(), "the next window reads it");
        // A window with no settings keeps the choice for the run.
        let mut bare = DiacraftApp::new(Session::new(), None);
        assert!(!bare.search_collapsed());
        bare.set_search_collapsed(true);
        assert!(bare.search_collapsed());
    }

    /// The language of the window's words comes from a file a person edits: a text that is no language tag (a long one, an empty one, one with a blank, a
    /// quote or a control character inside) is English again, with a note in words, so that the window never reads more than a short tag each frame. A tag
    /// DiaCraft has no labels for stays as written, and its labels show in English.
    #[test]
    fn a_display_language_that_is_no_tag_is_english_with_a_note() {
        let bad = [
            "x".repeat(129),
            "de".repeat(500),
            String::new(),
            " ".repeat(1 << 16),
            "de DE".to_owned(),
            "\"de\"".to_owned(),
            "de\u{0}".to_owned(),
            "d\u{e9}".to_owned(),
        ];
        for value in bad {
            let mut prefs = WindowPrefs::default();
            prefs.interface.display_language.clone_from(&value);
            let notes = prefs.sanitize();
            assert_eq!(prefs.interface.display_language, "en", "{value:?}");
            assert!(notes.len() == 1 && notes.iter().all(|n| n.contains("interface.display_language")), "{value:?}: {notes:?}");
        }
        let good = ["en", "auto", "AUTO", " de ", "de-DE", "pt_BR.UTF-8", "sr_RS@latin", "pt", "zz", &"x".repeat(128)];
        for value in good {
            let mut prefs = WindowPrefs::default();
            prefs.interface.display_language = value.to_owned();
            assert!(prefs.sanitize().is_empty(), "{value:?}");
            assert_eq!(prefs.interface.display_language, value);
        }
        // From the file: the note reaches the person, and the window shows English.
        let host = Arc::new(MemoryHost::default());
        host.set_config(&format!("schema_version = 1\n[interface]\ndisplay_language = \"{}\"\n", "de".repeat(500)));
        let (profile, report) = Profile::<WindowPrefs>::open_host(host, LocaleSource::Fixed(None));
        assert!(report.notes.iter().any(|n| n.contains("interface.display_language")), "{:?}", report.notes);
        let app = DiacraftApp::new(Session::new(), None).with_prefs(profile);
        assert!(app.display_language() == craft_i18n::Lang::EN);
    }
}
