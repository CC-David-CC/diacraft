//! KeyTips: the small letter boxes that Alt or F10 puts over the ribbon.
//!
//! **The letters are data.** Each tab, group and ribbon control carries its key in `spec.rs` (`""`: none, so no box), and so does each row of a menu; the File
//! view's rail entries carry theirs in `backstage.rs`, the first level's other controls are [`CHROME`] here, the rows of a colour palette [`palette_rows`] and the
//! controls of the File view's pages [`NEW_SEARCH`], [`NEW_TILES`], [`OPEN_KEYS`] and [`PRINT_KEYS`]. A row the spec marks `unknown` has no key until a measurement gives
//! it one.
//!
//! **The keys are read before egui reads them** ([`DiacraftApp::keytips_input`], from the window's `raw_input_hook`), so that while the boxes show, no key reaches a
//! text box, the focus, the shortcut table or the drawing. A key that presses a control only records which ([`Target`]), and the control, drawn in the same
//! frame, does what a click on it does ([`DiacraftApp::keytips_take`]).
//!
//! **The levels** are the first level, the File view's rail and the pages it opens by key (New, Open and Print; Escape goes back to the rail), a tab's, the card of
//! a folded group and a menu a key opened, with what was typed of a two-character key. In a menu each row with a key has a box, its sub-menus being levels of their own (the boxes are on the sub-menu open deepest), and a
//! key clicks its row as a pointer would (egui's accessibility click). The arrows, Enter and Space are egui's, and Escape closes the menu and goes back a level.
//! Where the reference's behaviour is not yet read (a wrong key, narrowing, F10 while showing), the project rules of are built.
//!
//! **The collapsed ribbon**: a tab's key shows that tab's body over the page, and the body folds away when the KeyTips and any menu of it are gone.
//!
//! **Where** ([`Reach`], read each frame): the Windows and Linux desktop take Alt and F10. A Mac desktop takes a tap of Option, or of Shift+Option, only
//! once the person chose it ([`MacKeyTips`]). The browser version takes Alt+Period, Control+Period where the browser runs on a Mac, and Alt and F10
//! only in a browser and kind of window measured safe (`page_host.rs`).

use egui::accesskit::{Action as AccessAction, ActionRequest, TreeId};
use egui::os::OperatingSystem;
use egui::{Align2, Context, CornerRadius, Event, Id, Key, LayerId, Modifiers, Order, Rect, Stroke, StrokeKind, Vec2, pos2, vec2};
use serde_json::{Value, json};

use super::controls::ctl_enabled;
use super::spec::{self, Body, Ctl, Group, Kind, Palette, TabContext};
use crate::app::DiacraftApp;
use crate::new_page::NewTab;
use crate::state::BackstagePage;
use crate::theme::{self, Tokens};

/// The key of the File tab.
pub(crate) const FILE_KEY: &str = "F";

/// The name of the area that shows a tab's body over the page while the ribbon is collapsed.
pub(crate) const OVERLAY_ID: &str = "ribbon_overlay";

/// The name the title bar draws its search box under, and the key tip of it.
const SEARCH_ELEMENT: &str = "titlebar.search";

/// The name the title bar draws the account under.
const ACCOUNT_ELEMENT: &str = "titlebar.account";

/// A control of the first level or of the File view that is not a tab nor an entry of the rail: the Quick Access Toolbar's buttons, numbered from the left
/// Search, and the controls at the right end.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Chrome {
    pub key: &'static str,
    /// The name the window draws it under (`ui.elements`).
    pub element: &'static str,
    /// What its key presses: the toolbar button of this name, or nothing yet.
    pub button: Option<&'static str>,
    /// Whether the key does anything yet. `false`: its box is greyed and its key does nothing.
    pub ready: bool,
}

/// The first level beside the tabs. **Undo** waits for its list of actions (`2` opens it in the reference application, and DiaCraft has no such list; the task that
/// builds it flips its `ready`). **Search** (`Q`) opens the title bar's search box. **The right end**: the account, Share and the arrow at the
/// ribbon's lower right, which does nothing until the menu of how the ribbon shows is built; none of the three does anything yet, so their boxes are greyed. Share has
/// no box where the tab row is too narrow to draw it, and the arrow none while the ribbon is collapsed.
pub(crate) const CHROME: &[Chrome] = &[
    Chrome { key: "1", element: "qat.Save", button: Some("Save"), ready: true },
    Chrome { key: "2", element: "qat.Undo", button: Some("Undo"), ready: false },
    Chrome { key: "3", element: "qat.Redo", button: Some("Redo"), ready: true },
    Chrome { key: "Q", element: SEARCH_ELEMENT, button: None, ready: true },
    Chrome { key: "ZP", element: ACCOUNT_ELEMENT, button: None, ready: false },
    Chrome { key: "ZR", element: "ribbon.collapse", button: None, ready: false },
    Chrome { key: "ZS", element: "tab_end.Share", button: None, ready: false },
];

/// The File view's boxes beside those of its rail: the account in the title bar, which shows over the File view too. It does nothing yet.
pub(crate) const FILE_CHROME: &[Chrome] = &[Chrome { key: "G", element: ACCOUNT_ELEMENT, button: None, ready: false }];

/// How many sub-menus deep a menu is followed: Line, then Arrows, then Begin Arrow.
const MENU_DEPTH: usize = 4;

/// The most rows of an open menu that are remembered for their keys.
const MAX_ROWS: usize = 200;

/// The rows of a colour palette that take a key in an open menu, with it: Use Default, No Fill or No Line, and More Colors.... A palette that has no
/// theme colours has no Use Default, one whose colour cannot be taken away no No Fill, and a palette that takes no keys none. The swatches take none.
pub(crate) fn palette_rows(palette: Palette) -> Vec<(&'static str, &'static str)> {
    let rows = [("default", "U", palette.themed), ("none", "N", palette.none.is_some()), ("more", "M", true)];
    rows.into_iter().filter(|(.., shown)| palette.keyed && *shown).map(|(row, key, _)| (row, key)).collect()
}

/// The New page's tiles with keys of their own on its Featured heading: Blank drawing D and Basic Diagram L.
pub(crate) const NEW_TILES: [(&str, &str); 2] = [("backstage.tile.blank", "D"), ("backstage.tile.template.basic_diagram", "L")];

/// The New page's search box S, which puts the keyboard in it, and the magnifier button G, which starts the search (the twins of the reference's "Search for
/// online templates" and "Start searching"; the owner's ruling of 2026-12-12). The last is whether the key puts the keyboard on the control rather than clicking it.
pub(crate) const NEW_SEARCH: [(&str, &str, bool); 2] = [("backstage.template.search", "S", true), ("backstage.template.search_button", "G", false)];

/// The keys of the Featured tiles after those two, by their place: a ninth and later take none.
pub(crate) const MORE_TILE_KEYS: [&str; 8] = ["M1", "M2", "M3", "M4", "M5", "M6", "M7", "M8"];

/// The Open page's places and its list's tab, with their keys.
pub(crate) const OPEN_KEYS: [(&str, &str); 4] =
    [("open.place.Recent", "R"), ("open.place.ThisPC", "C"), ("open.place.Browse", "O"), ("open.tab.Drawings", "Y1")];

/// The keys of the drawings of the Open page's list, favourites first, by their place: an eighth and later take none.
pub(crate) const RECENT_KEYS: [&str; 7] = ["Y3", "Y4", "Y5", "Y6", "Y7", "Y8", "Y9"];

/// The Print page's controls, their keys, and whether the key puts the keyboard on the control rather than clicking it: Copies, Pages and to are numbers with a
/// button on each side, so the key moves the keyboard to the plus button, or to the minus button at the highest value, from which Space or Enter changes the
/// number (the owner's ruling of 2026-12-10). Zoom, Cancel, Refresh and the choices the reference has no twin of have none.
pub(crate) const PRINT_KEYS: [(&str, &str, bool); 9] = [
    ("print.start", "P", false),
    ("print.copies", "N", true),
    ("print.printer", "I", false),
    ("print.from", "H", true),
    ("print.to", "J", true),
    ("print.collate", "C", false),
    ("print.page_setup", "G", false),
    ("print.headerFooter", "E", false),
    ("print.fit", "W", false),
];

/// The keys Alt held down with them acts on as Alt and then the key do.
const ALT_HELD: [(Key, &str); 3] = [(Key::H, "H"), (Key::F, FILE_KEY), (Key::Q, "Q")];

/// What a press of a key asks of a control that the next drawing does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    /// The control `id` of the tab labelled `tab`.
    Control { tab: &'static str, id: &'static str },
    /// The button of the folded group `group` of the tab `tab`.
    Fold { tab: &'static str, group: &'static str },
    /// The Quick Access Toolbar's button of this name.
    Toolbar(&'static str),
    /// The File view's rail entry with this label.
    Rail(&'static str),
}

/// The level whose boxes show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Level {
    First,
    /// The rail of the File view.
    File,
    /// A page of the File view that a key of the rail opened: its controls have the boxes.
    Page(BackstagePage),
    /// The tab with this label.
    Tab(&'static str),
    /// The card of a folded group of the tab.
    Card {
        tab: &'static str,
        group: &'static str,
    },
    /// The menu of a control of the tab, opened by its key, from the card of `card` if the control was in one.
    Menu {
        tab: &'static str,
        card: Option<&'static str>,
        control: &'static str,
    },
}

#[derive(Clone, Debug)]
struct Open {
    level: Level,
    /// The first character of a two-character key, typed.
    typed: String,
    /// The tabs that showed when the first of these levels opened: when the object of a contextual one is no longer there, the boxes close.
    seen: TabContext,
}

/// An Alt key that is down and may be a tap (pressed and released alone). On a Mac the key is Option.
#[derive(Clone, Copy, Debug)]
struct Tap {
    key: Key,
    /// An Alt modifier was told of while it was down. **AltGr never is on Linux**: the key is the right Alt by position and no modifier goes with it.
    alt: bool,
    /// Shift was told of while it was down: the tap of Shift+Option needs it.
    shift: bool,
    /// Something else happened while it was down: another key, a click, the wheel, Ctrl, or Shift where the tap is not of Shift+Option.
    spoiled: bool,
}

/// What shows KeyTips on a Mac desktop: nothing until the person chooses a key in File, Options, Advanced (`window.macKeyTips`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum MacKeyTips {
    #[default]
    Off,
    /// A tap of Option.
    Option,
    /// A tap of Option with Shift.
    ShiftOption,
}

impl MacKeyTips {
    /// The words of the three, as the settings file keeps them and the command takes them.
    pub(crate) const WORDS: [&'static str; 3] = ["off", "option", "shift_option"];

    pub(crate) fn from_word(word: &str) -> Option<MacKeyTips> {
        [MacKeyTips::Off, MacKeyTips::Option, MacKeyTips::ShiftOption].into_iter().find(|choice| choice.word() == word)
    }

    pub(crate) fn word(self) -> &'static str {
        let [off, option, shift_option] = MacKeyTips::WORDS;
        match self {
            MacKeyTips::Off => off,
            MacKeyTips::Option => option,
            MacKeyTips::ShiftOption => shift_option,
        }
    }
}

/// What the window this one runs in takes to show the boxes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reach {
    /// Nothing: a Mac desktop with KeyTips off, or a system none are built for.
    None,
    /// The Windows and Linux desktop: Alt and F10.
    Desktop,
    /// A Mac desktop: a tap of the key chosen, and never F10.
    Mac(MacKeyTips),
    /// A browser's page: the period chord, and Alt and F10 as the desktop only where they are `measured` safe.
    Browser { measured: bool },
}

impl Reach {
    /// Whether a tap of Alt and F10 show the boxes as on the desktop: there, and in a browser and kind of window measured safe.
    fn as_the_desktop(self) -> bool {
        matches!(self, Reach::Desktop | Reach::Browser { measured: true })
    }
}

/// What the window keeps of KeyTips.
#[derive(Debug, Default)]
pub struct KeyTips {
    open: Option<Open>,
    tap: Option<Tap>,
    /// The control a key asked to press, until it is drawn.
    press: Option<Target>,
    /// The groups of the tab last drawn that are folded into a button: their controls are not drawn, so they take no key, and the button takes the group's.
    pub(crate) folded: Vec<&'static str>,
    /// The tab whose body shows over the page because a key asked for it while the ribbon was collapsed.
    overlay: Option<&'static str>,
    /// A menu or a card the boxes were in is to be closed at the end of this frame (they were hidden by a command).
    drop_menus: bool,
    /// The system the window runs on (set each frame; the browser's is its user agent's).
    os: Option<OperatingSystem>,
    /// The browser's period chord is down: its repeats toggle nothing.
    chord_held: bool,
    /// The menu whose rows have the boxes: the one a key opened, or the sub-menu of it open deepest, as the last frame drew it.
    menu: Option<&'static Ctl>,
    /// The widget of each row of the open menu, or control of the File view's page, that a key can reach, as the frame drew it.
    rows: Vec<Reached>,
    /// What a key asked of one of them: told to egui with this frame's events, as a click or as the keyboard moved to it.
    asked: Option<(Id, AccessAction)>,
}

/// A row of a menu or a control of a page as a frame drew it: what a key can reach.
#[derive(Debug)]
struct Reached {
    /// The name the window draws it under (`ui.elements`).
    element: String,
    id: Id,
    enabled: bool,
}

/// What a key typed at a level does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    File,
    Tab(&'static str),
    /// Presses a control, which closes the boxes.
    Press(Target),
    /// Presses a control that opens a menu, whose level follows.
    Menu {
        id: &'static str,
    },
    /// Opens the card of a folded group, whose level follows.
    Card {
        group: &'static str,
    },
    /// Opens the title bar's search box.
    Search,
    /// Clicks a row of the open menu: it does what a click on the row does, and a row with a sub-menu opens it, with boxes of its own.
    Row,
    /// Opens a page of the File view, as its rail's entry does, whose level follows.
    Page {
        entry: &'static str,
        page: BackstagePage,
    },
    /// Clicks a control of the File view's page, or with `focus` puts the keyboard on it, and the boxes go.
    Control {
        focus: bool,
    },
    /// Does nothing: a control with no use yet.
    Nothing,
}

/// One box of a level.
#[derive(Clone, Debug)]
struct Tip {
    key: &'static str,
    enabled: bool,
    action: Action,
    /// The name the window draws the control under (`ui.elements`).
    element: String,
    spot: Spot,
}

/// Where on its control a box sits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spot {
    /// Under a tab's caption.
    Tab,
    /// Under the lower edge of a box.
    Under,
    /// A button: at the bottom middle of a large one, over the lower half of a small one under its icon.
    Button,
    /// An entry of the File view's rail: under its caption, or, where the rail is short of room, beside its icon.
    Rail,
    /// A row of an open menu: over its icon.
    Row,
}

/// The box of a control of a page of the File view that the frame drew.
fn page_box(row: &Reached, key: &'static str, focus: bool) -> Tip {
    Tip { key, enabled: row.enabled, action: Action::Control { focus }, element: row.element.clone(), spot: Spot::Button }
}

fn is_alt(key: Key) -> bool {
    matches!(key, Key::AltLeft | Key::AltRight)
}

fn is_shift(key: Key) -> bool {
    matches!(key, Key::ShiftLeft | Key::ShiftRight)
}

/// A modifier key other than Alt, as its own press is told.
fn is_other_modifier(key: Key) -> bool {
    is_shift(key) || matches!(key, Key::ControlLeft | Key::ControlRight | Key::SuperLeft | Key::SuperRight)
}

/// Removes the characters a browser tells of before the press of the period chord (a browser says the character first, then the key), so that the chord types
/// nothing into the drawing, whether or not the boxes may show.
fn drop_chord_text(os: OperatingSystem, events: &mut Vec<Event>) {
    let mut chord_next = false;
    let mut kept: Vec<Event> = Vec::with_capacity(events.len());
    for event in std::mem::take(events).into_iter().rev() {
        match &event {
            Event::Key { key, physical_key, pressed, modifiers, .. } => {
                chord_next = *pressed && crate::shortcuts::is_keytips_chord(os, *physical_key, Some(*key), *modifiers);
            }
            Event::Text(_) if chord_next => continue,
            Event::ModifiersChanged(_) => {}
            _ => chord_next = false,
        }
        kept.push(event);
    }
    kept.reverse();
    *events = kept;
}

/// The character of a key that a box can hold: a letter or a digit.
fn character(key: Key) -> Option<char> {
    let name = key.name();
    let mut chars = name.chars();
    let first = chars.next()?;
    (chars.next().is_none() && first.is_ascii_alphanumeric()).then(|| first.to_ascii_uppercase())
}

/// Whether the control's key opens a menu under it: a menu, a split button or a gallery that has something to show.
pub(crate) fn opens_menu(ctl: &Ctl) -> bool {
    matches!(ctl.kind, Kind::Menu | Kind::Split | Kind::Gallery) && (!ctl.items.is_empty() || ctl.palette.is_some() || ctl.body != Body::None)
}

/// The controls of a group that have a key, its launcher too.
fn keyed_controls(group: &'static Group) -> impl Iterator<Item = &'static Ctl> {
    group.top_level().into_iter().chain(group.launcher.iter()).filter(|c| !c.key.is_empty())
}

/// Whether the object of a tab that shows only sometimes, which showed in `before`, is no longer there in `now`.
fn object_gone(before: TabContext, now: TabContext) -> bool {
    (before.container && !now.container) || (before.sheet && !now.sheet) || (before.swimlane && !now.swimlane) || (before.org_chart && !now.org_chart)
}

impl DiacraftApp {
    /// What this window takes to show the boxes: the browser's page whatever its system, and else what the system's desktop does.
    fn keytips_reach(&self) -> Reach {
        if let Some(host) = self.page.host() {
            return Reach::Browser { measured: host.alt_keys_safe() };
        }
        match self.ui.keytips.os {
            Some(OperatingSystem::Windows | OperatingSystem::Nix) => Reach::Desktop,
            Some(OperatingSystem::Mac) => match self.mac_keytips() {
                MacKeyTips::Off => Reach::None,
                choice => Reach::Mac(choice),
            },
            _ => Reach::None,
        }
    }

    /// Whether this window is a Mac's desktop one, where KeyTips are off until the person turns them on.
    pub(crate) fn on_a_mac_desktop(&self) -> bool {
        !self.in_browser() && self.ui.keytips.os == Some(OperatingSystem::Mac)
    }

    /// The key that shows KeyTips on a Mac: the person's setting, or this window's own for a window with no settings.
    pub(crate) fn mac_keytips(&self) -> MacKeyTips {
        self.prefs().map_or(self.ui.mac_keytips, |profile| MacKeyTips::from_word(&profile.get().interface.mac_keytips).unwrap_or_default())
    }

    /// Chooses it, and keeps it with the person's settings.
    pub(crate) fn set_mac_keytips(&mut self, choice: MacKeyTips) {
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.mac_keytips = choice.word().to_owned());
            }
            None => self.ui.mac_keytips = choice,
        }
    }

    /// Whether the window command `window.macKeyTips` can run: the key that shows KeyTips on a Mac is the Mac desktop's setting alone, since the browser version
    /// has its own keys.
    pub(crate) fn mac_keytips_enabled(&self) -> Result<(), String> {
        if self.on_a_mac_desktop() { Ok(()) } else { Err("only the desktop version on a Mac chooses a key for KeyTips".to_owned()) }
    }

    /// Whether the boxes may show now: this window takes a key for them, with no Presentation Mode or dialog over it.
    fn keytips_possible(&self) -> bool {
        self.keytips_reach() != Reach::None && !self.presenting() && !self.is_modal_open()
    }

    /// Notes the system the window runs on, once a frame.
    fn keytips_system(&mut self, ctx: &Context) {
        self.ui.keytips.os = Some(ctx.os());
    }

    /// Whether the window command `window.keyTips` can run.
    pub(crate) fn keytips_enabled(&self) -> Result<(), String> {
        if self.keytips_reach() == Reach::None {
            Err(if self.on_a_mac_desktop() {
                "KeyTips are off on a Mac: turn them on in File, Options, Advanced (window.macKeyTips)".to_owned()
            } else {
                "KeyTips are not built for this system".to_owned()
            })
        } else if self.presenting() {
            Err("the drawing is being presented".to_owned())
        } else if self.is_modal_open() {
            Err("a dialog is open".to_owned())
        } else {
            Ok(())
        }
    }

    /// `window.keyTips {show?}`: the first level on (the File view's own over an open File view), or the boxes of whatever level shows off.
    pub(crate) fn set_keytips(&mut self, show: Option<bool>) {
        let in_a_menu = self.keytips_in_menu_or_card();
        let shown = show.unwrap_or(self.ui.keytips.open.is_none());
        self.close_keytips();
        if shown {
            let level = self.top_level();
            self.open_keytips(level);
        }
        self.ui.keytips.drop_menus |= in_a_menu;
    }

    /// What `window.state` says: the level (`first`, `File` or a tab's label), what is typed of a two-character key, and the folded group's card or the menu
    /// the boxes are in, if any; `null` while no box shows.
    pub(crate) fn keytips_state(&self) -> Value {
        self.ui.keytips.open.as_ref().map_or(Value::Null, |open| {
            let (level, card, menu) = match open.level {
                Level::First => ("first", None, None),
                Level::File | Level::Page(_) => ("File", None, None),
                Level::Tab(label) => (label, None, None),
                Level::Card { tab, group } => (tab, Some(group), None),
                Level::Menu { tab, card, control } => (tab, card, Some(control)),
            };
            let mut state = json!({"level": level, "typed": open.typed});
            if let (Some(map), Level::Page(page)) = (state.as_object_mut(), open.level) {
                map.insert("page".to_owned(), json!(page.name()));
            }
            if let (Some(map), Some(card)) = (state.as_object_mut(), card) {
                map.insert("card".to_owned(), json!(card));
            }
            if let (Some(map), Some(menu)) = (state.as_object_mut(), menu) {
                map.insert("menu".to_owned(), json!(menu));
            }
            state
        })
    }

    /// Whether the boxes are in a menu a key opened: the text editor leaves the keyboard to it.
    pub(crate) fn keytips_in_menu(&self) -> bool {
        self.ui.keytips.open.as_ref().is_some_and(|open| matches!(open.level, Level::Menu { .. }))
    }

    fn keytips_in_menu_or_card(&self) -> bool {
        self.ui.keytips.open.as_ref().is_some_and(|open| matches!(open.level, Level::Menu { .. } | Level::Card { .. }))
    }

    /// The tab whose body is to show over the page: the one a key asked for while the ribbon was collapsed.
    pub(crate) fn keytips_overlay(&self) -> Option<&'static str> {
        self.ui.keytips.overlay.filter(|tab| self.ui.tab == *tab)
    }

    /// Moves to `level` with nothing typed, keeping what showed when the boxes were first shown.
    fn open_keytips(&mut self, level: Level) {
        self.ui.keytips.menu = None;
        let seen = match &self.ui.keytips.open {
            Some(open) => open.seen,
            None => self.tab_context(),
        };
        self.ui.keytips.open = Some(Open { level, typed: String::new(), seen });
    }

    /// The level a tap of Alt, F10 and `window.keyTips` open from nothing: the first level, or the File view's own over an open File view, whichever way it was
    /// opened (a click that opened it and Alt, F show the same boxes). **The one place that decides it.**
    fn top_level(&self) -> Level {
        if self.ui.backstage.is_some() { Level::File } else { Level::First }
    }

    fn close_keytips(&mut self) {
        self.ui.keytips.open = None;
    }

    /// Closes the menus and the folded group's card.
    fn close_menus(&mut self, ctx: &Context) {
        egui::Popup::close_all(ctx);
        self.ui.fold_card = None;
        ctx.request_repaint();
    }

    /// Hides the boxes, and the menu or the card they were in.
    fn cancel_keytips(&mut self, ctx: &Context) {
        if self.keytips_in_menu_or_card() {
            self.close_menus(ctx);
        }
        self.close_keytips();
    }

    /// Asks for the control `target` to be pressed as it is drawn, as a key tip does: the search box drops a gallery with it.
    pub(crate) fn keytips_ask(&mut self, target: Target) {
        self.ui.keytips.press = Some(target);
    }

    /// Whether the group of the tab last drawn is folded into a button.
    pub(crate) fn keytips_folded(&self, group: &'static str) -> bool {
        self.ui.keytips.folded.contains(&group)
    }

    /// Whether the boxes show.
    pub(crate) fn keytips_showing(&self) -> bool {
        self.ui.keytips.open.is_some()
    }

    /// Whether a key asked to press `target`: the control that is it, once.
    pub(crate) fn keytips_take(&mut self, target: Target) -> bool {
        let asked = self.ui.keytips.press == Some(target);
        if asked {
            self.ui.keytips.press = None;
        }
        asked
    }

    /// Reads the frame's events before egui does: a tap of Alt, F10, Alt held with a first-level key, and while the boxes show every key. The events
    /// KeyTips take are removed from `events`.
    pub(crate) fn keytips_input(&mut self, ctx: &Context, events: &mut Vec<Event>) {
        self.keytips_system(ctx);
        // A press a frame before that no control took (a control that stopped being drawn) is forgotten.
        self.ui.keytips.press = None;
        let os = ctx.os();
        if self.in_browser() {
            drop_chord_text(os, events);
        }
        if !self.keytips_possible() {
            self.ui.keytips.tap = None;
            self.ui.keytips.chord_held = false;
            self.ui.keytips.rows.clear();
            self.ui.keytips.asked = None;
            self.close_keytips();
            return;
        }
        let reach = self.keytips_reach();
        let browser = matches!(reach, Reach::Browser { .. });
        // On the Mac and in a browser, a modifier pressed on its own is part of the chord or the tap to come: Control before the period, Shift with Option.
        let modifiers_wait = matches!(reach, Reach::Browser { .. } | Reach::Mac(_));
        // Whether the last key pressed was taken: the character that comes with it is not typed either, though the key may have closed the boxes.
        let mut ate = false;
        let mut kept = Vec::with_capacity(events.len());
        for event in std::mem::take(events) {
            match &event {
                Event::Key { key, pressed, repeat, modifiers, .. } if is_alt(*key) => {
                    if !pressed {
                        self.ui.keytips.chord_held = false;
                    }
                    self.alt_key(ctx, reach, *key, *pressed, *repeat, *modifiers);
                }
                Event::Key { key, physical_key, pressed: true, modifiers, .. }
                    if browser && crate::shortcuts::is_keytips_chord(os, *physical_key, Some(*key), *modifiers) =>
                {
                    // The browser's chord. A web page is not told that a key repeats, so a second press with no release between is one.
                    self.spoil_tap();
                    if !std::mem::replace(&mut self.ui.keytips.chord_held, true) {
                        self.toggle_by_key(ctx);
                    }
                    ate = true;
                    continue;
                }
                Event::Key { key, physical_key, pressed: false, .. }
                    if physical_key.unwrap_or(*key) == Key::Period || matches!(key, Key::ControlLeft | Key::ControlRight) =>
                {
                    self.ui.keytips.chord_held = false;
                }
                Event::Key { key, pressed: true, .. } if modifiers_wait && is_other_modifier(*key) => {
                    // Shift with Option is a tap of its own: its press spoils none.
                    if !(reach == Reach::Mac(MacKeyTips::ShiftOption) && is_shift(*key)) {
                        self.spoil_tap();
                    }
                }
                Event::Key { key, pressed: true, modifiers, .. } => {
                    self.spoil_tap();
                    ate = self.key_pressed(ctx, *key, *modifiers);
                    if ate {
                        ctx.request_repaint();
                        continue;
                    }
                }
                Event::Text(_) | Event::Paste(_) | Event::Copy | Event::Cut | Event::Ime(_) => {
                    // A menu a key opened may hold a box to type in (a colour): that box has them.
                    let to_a_box = self.keytips_in_menu() && ctx.text_edit_focused();
                    if (self.ui.keytips.open.is_some() || ate) && !to_a_box {
                        continue;
                    }
                }
                Event::ModifiersChanged(modifiers) => self.tap_modifiers(reach, *modifiers),
                Event::PointerButton { pressed: true, .. } => {
                    // A click closes the boxes, and does what it would do anyway.
                    self.spoil_tap();
                    self.close_keytips();
                }
                Event::MouseWheel { .. } => self.spoil_tap(),
                Event::WindowFocused(false) => {
                    self.ui.keytips.tap = None;
                    self.ui.keytips.chord_held = false;
                    self.close_keytips();
                }
                _ => {}
            }
            kept.push(event);
        }
        // A key asked for a row of an open menu or a control of a page: egui takes it as a click on it, or as the keyboard moved to it.
        if let Some((id, action)) = self.ui.keytips.asked.take() {
            let request = ActionRequest { action, target_tree: TreeId::ROOT, target_node: id.accesskit_id(), data: None };
            kept.push(Event::AccessKitActionRequest(request));
            ctx.request_repaint();
        }
        self.ui.keytips.rows.clear();
        *events = kept;
    }

    /// Remembers the widget `id` that the window drew as `element`, a row of an open menu or a control of a page of the File view, so that its key can reach it.
    /// Kept only while the boxes are in a menu or on a page.
    pub(crate) fn keytips_row(&mut self, element: &str, id: Id, enabled: bool) {
        if !self.ui.keytips.open.as_ref().is_some_and(|open| matches!(open.level, Level::Menu { .. } | Level::Page(_))) {
            return;
        }
        let rows = &mut self.ui.keytips.rows;
        if let Some(row) = rows.iter_mut().find(|row| row.element == element) {
            (row.id, row.enabled) = (id, enabled);
        } else if rows.len() < MAX_ROWS {
            rows.push(Reached { element: element.to_owned(), id, enabled });
        }
    }

    fn spoil_tap(&mut self) {
        if let Some(tap) = &mut self.ui.keytips.tap {
            tap.spoiled = true;
        }
    }

    fn tap_modifiers(&mut self, reach: Reach, modifiers: Modifiers) {
        let with_shift = reach == Reach::Mac(MacKeyTips::ShiftOption);
        if let Some(tap) = &mut self.ui.keytips.tap {
            tap.alt |= modifiers.alt;
            tap.shift |= modifiers.shift;
            tap.spoiled |= modifiers.ctrl || modifiers.command || modifiers.mac_cmd || (modifiers.shift && !with_shift);
        }
    }

    /// A press or a release of an Alt key (Option on a Mac): a tap is a press and a release with nothing between them and no other modifier, but
    /// that a Mac set to Shift+Option needs Shift as well. Nothing in a browser not measured safe.
    fn alt_key(&mut self, ctx: &Context, reach: Reach, key: Key, pressed: bool, repeat: bool, modifiers: Modifiers) {
        if !(reach.as_the_desktop() || matches!(reach, Reach::Mac(_))) {
            return;
        }
        let with_shift = reach == Reach::Mac(MacKeyTips::ShiftOption);
        let other = modifiers.ctrl || modifiers.command || modifiers.mac_cmd || (modifiers.shift && !with_shift);
        if pressed {
            if repeat || self.ui.keytips.tap.is_some_and(|t| t.key == key) {
                return;
            }
            // A second Alt key over the first is no tap.
            let second = self.ui.keytips.tap.is_some();
            self.ui.keytips.tap = Some(Tap { key, alt: modifiers.alt, shift: modifiers.shift, spoiled: second || other });
        } else if let Some(tap) = self.ui.keytips.tap
            && tap.key == key
        {
            self.ui.keytips.tap = None;
            let shifted = !with_shift || tap.shift || modifiers.shift;
            if !tap.spoiled && !other && shifted && (tap.alt || modifiers.alt) {
                self.toggle_by_key(ctx);
            }
        }
    }

    /// Alt or F10 alone, or the browser's period chord: hides the boxes (and the menu or card they are in), or shows the first level, or the File view's own
    /// ([`Self::top_level`]). Not over a menu or a card opened another way, which have no letters.
    fn toggle_by_key(&mut self, ctx: &Context) {
        if self.ui.keytips.open.is_some() {
            self.cancel_keytips(ctx);
        } else if !self.menu_open(ctx) {
            let level = self.top_level();
            self.open_keytips(level);
        }
        ctx.request_repaint();
    }

    /// What a press of `key` does; `true` if KeyTips take it, so that nothing else reads it.
    fn key_pressed(&mut self, ctx: &Context, key: Key, modifiers: Modifiers) -> bool {
        let reach = self.keytips_reach();
        if key == Key::F10 && modifiers.is_none() && reach.as_the_desktop() {
            self.toggle_by_key(ctx);
            return true;
        }
        let Some(level) = self.ui.keytips.open.as_ref().map(|open| open.level) else {
            // Alt held with a key is the desktop's of Windows and Linux alone: a browser keeps those chords, and Option types a character on a Mac.
            return reach == Reach::Desktop && self.alt_held(ctx, key, modifiers);
        };
        // A chord with Ctrl or Command is a shortcut, and Shift+F10 the shortcut menu: the boxes go and the press is theirs.
        if modifiers.ctrl || modifiers.command || modifiers.mac_cmd || key == Key::F10 {
            self.close_keytips();
            return false;
        }
        if key == Key::Escape {
            return self.keytips_back(ctx);
        }
        if matches!(level, Level::Menu { .. }) {
            // The arrows, Enter, Space and Tab are the menu's; a letter or a digit is the key of a row, unless a box of the menu has the keyboard.
            let Some(c) = character(key).filter(|_| !ctx.text_edit_focused()) else { return false };
            self.keytips_type(ctx, c);
            return true;
        }
        match key {
            Key::Enter | Key::Tab | Key::ArrowLeft | Key::ArrowRight | Key::ArrowUp | Key::ArrowDown => self.cancel_keytips(ctx),
            _ => {
                // Alt held with another key is a shortcut of the window's (Alt+F7); a letter or digit is typed as a key.
                match character(key) {
                    Some(c) => self.keytips_type(ctx, c),
                    None if modifiers.alt => {
                        self.close_keytips();
                        return false;
                    }
                    None => {}
                }
            }
        }
        true
    }

    /// Alt held with H, F or Q while no box shows: as Alt and then the key.
    fn alt_held(&mut self, ctx: &Context, key: Key, modifiers: Modifiers) -> bool {
        let alt_only = modifiers.alt && !(modifiers.ctrl || modifiers.command || modifiers.mac_cmd || modifiers.shift);
        let may = alt_only && self.ui.backstage.is_none() && !self.menu_open(ctx);
        let Some((_, letters)) = ALT_HELD.iter().find(|(k, _)| *k == key).filter(|_| may) else { return false };
        // The press itself spoils a tap of Alt: its release shows nothing.
        if let Some(tip) = self.tips(Level::First).into_iter().find(|t| t.key == *letters)
            && tip.enabled
        {
            self.run_tip(ctx, &tip);
        }
        true
    }

    /// Esc: after the first character of a key, the whole level again; else up one level, closing the menu or the card of it, or off the first.
    /// `false` where the key is not the boxes': in the File view, which Escape leaves.
    fn keytips_back(&mut self, ctx: &Context) -> bool {
        let Some(open) = &mut self.ui.keytips.open else { return false };
        if !open.typed.is_empty() {
            open.typed.clear();
            return true;
        }
        let level = open.level;
        match level {
            Level::First => self.close_keytips(),
            Level::File => {
                self.close_keytips();
                return false;
            }
            // Back to the rail's boxes, the page staying.
            Level::Page(_) => self.open_keytips(Level::File),
            Level::Tab(_) => self.open_keytips(Level::First),
            Level::Card { tab, .. } => {
                self.close_menus(ctx);
                self.open_keytips(Level::Tab(tab));
            }
            Level::Menu { tab, card, .. } => {
                egui::Popup::close_all(ctx);
                self.open_keytips(card.map_or(Level::Tab(tab), |group| Level::Card { tab, group }));
            }
        }
        true
    }

    /// A letter or a digit typed while the boxes show: a whole key does what its control does, the start of a two-character key narrows the boxes, and a wrong
    /// key or a greyed control does nothing.
    fn keytips_type(&mut self, ctx: &Context, c: char) {
        let Some(open) = &self.ui.keytips.open else { return };
        let (level, mut typed) = (open.level, open.typed.clone());
        typed.push(c);
        let tips = self.tips(level);
        if let Some(tip) = tips.iter().find(|t| t.key == typed) {
            if tip.enabled {
                self.run_tip(ctx, tip);
            }
        } else if tips.iter().any(|t| t.key.starts_with(&typed))
            && let Some(open) = &mut self.ui.keytips.open
        {
            open.typed = typed;
        }
    }

    /// Does what the box's key does: the File view, a tab, a menu, a folded group's card, or a press of a control, which its drawing does.
    fn run_tip(&mut self, ctx: &Context, tip: &Tip) {
        // The tab and the card of the level the key was typed at.
        let (tab, card) = match self.ui.keytips.open.as_ref().map(|open| open.level) {
            Some(Level::Tab(tab)) => (tab, None),
            Some(Level::Card { tab, group }) => (tab, Some(group)),
            _ => ("", None),
        };
        match tip.action {
            Action::File => {
                self.ui.backstage = Some(BackstagePage::Home);
                self.open_keytips(Level::File);
            }
            Action::Tab(label) => {
                self.ui.tab = label.to_owned();
                if label == spec::DEVELOPER_TAB {
                    // The reference shows no boxes on Developer: its key opens the tab and the boxes go, so the next letters reach the drawing.
                    self.close_keytips();
                } else {
                    // A collapsed ribbon shows the tab's body over the page while the boxes show.
                    self.ui.keytips.overlay = self.ui.ribbon_collapsed.then_some(label);
                    self.open_keytips(Level::Tab(label));
                }
            }
            Action::Press(target) => {
                self.ui.keytips.press = Some(target);
                self.close_keytips();
            }
            Action::Menu { id } => {
                self.ui.keytips.press = Some(Target::Control { tab, id });
                // The arrows move in the menu only while nothing else has the keyboard.
                ctx.memory_mut(|m| {
                    if let Some(focused) = m.focused() {
                        m.surrender_focus(focused);
                    }
                });
                self.open_keytips(Level::Menu { tab, card, control: id });
            }
            Action::Card { group } => {
                self.ui.keytips.press = Some(Target::Fold { tab, group });
                self.open_keytips(Level::Card { tab, group });
            }
            Action::Search => {
                self.close_keytips();
                self.search_open();
            }
            Action::Row => {
                self.ask_of(&tip.element, AccessAction::Click);
                if let Some(open) = &mut self.ui.keytips.open {
                    open.typed.clear();
                }
            }
            Action::Page { entry, page } => {
                self.ui.keytips.press = Some(Target::Rail(entry));
                self.open_keytips(Level::Page(page));
            }
            Action::Control { focus } => {
                self.ask_of(&tip.element, if focus { AccessAction::Focus } else { AccessAction::Click });
                self.close_keytips();
            }
            Action::Nothing => {}
        }
    }

    /// Asks `action` of the widget drawn as `element`, with the next events egui reads.
    fn ask_of(&mut self, element: &str, action: AccessAction) {
        self.ui.keytips.asked = self.ui.keytips.rows.iter().find(|row| row.element == element).map(|row| (row.id, action));
    }

    /// The boxes of `level`, in the order of the window.
    fn tips(&self, level: Level) -> Vec<Tip> {
        match level {
            Level::First => self.first_tips(),
            Level::File => self.file_tips(),
            Level::Page(page) => self.page_tips(page),
            Level::Tab(label) => spec::tab_by_label(label).map_or_else(Vec::new, |tab| self.tab_tips(tab)),
            Level::Card { tab, group } => spec::tab_by_label(tab).map_or_else(Vec::new, |tab| self.card_tips(tab, group)),
            Level::Menu { .. } => self.menu_tips(),
        }
    }

    /// The boxes of the open menu: one on each of its rows that has a key, and on the keyed rows of its palette. A tile, a swatch and a list take none.
    fn menu_tips(&self) -> Vec<Tip> {
        let Some(menu) = self.ui.keytips.menu else { return Vec::new() };
        let row = |key: &'static str, element: String, enabled: bool| Tip { key, enabled, action: Action::Row, element, spot: Spot::Row };
        let mut tips: Vec<Tip> = menu
            .items
            .iter()
            .filter(|item| !item.key.is_empty())
            .map(|item| row(item.key, format!("menu.{}", item.id), ctl_enabled(self, item)))
            .collect();
        if let Some(palette) = menu.palette {
            let usable = menu.command.is_some_and(|c| self.command_enabled(c).is_ok());
            tips.extend(palette_rows(palette).into_iter().map(|(name, key)| row(key, format!("palette.{}.{name}", palette.key), usable)));
        }
        tips
    }

    /// The menu of `control` of the tab `tab` that the boxes go on: the sub-menu open deepest in it, found by the rows this frame drew.
    fn deepest_menu(&self, tab: &str, control: &str) -> Option<&'static Ctl> {
        let tab = spec::tab_by_label(tab)?;
        let mut menu = tab.groups.iter().flat_map(|g| g.top_level().into_iter().chain(g.launcher.iter())).find(|c| c.id == control)?;
        for _ in 0..MENU_DEPTH {
            let open = menu.items.iter().find(|row| self.sub_menu_drawn(row));
            let Some(open) = open else { break };
            menu = open;
        }
        Some(menu)
    }

    fn first_tips(&self) -> Vec<Tip> {
        let mut tips = vec![Tip { key: FILE_KEY, enabled: true, action: Action::File, element: format!("tab.{}", spec::FILE_TAB), spot: Spot::Tab }];
        tips.extend(spec::visible_tabs(self.tab_context()).into_iter().filter(|t| !t.key.is_empty()).map(|t| Tip {
            key: t.key,
            enabled: true,
            action: Action::Tab(t.label),
            element: format!("tab.{}", t.label),
            spot: Spot::Tab,
        }));
        tips.extend(CHROME.iter().map(|c| self.chrome_tip(c)));
        tips
    }

    fn chrome_tip(&self, c: &Chrome) -> Tip {
        let search = c.element == SEARCH_ELEMENT;
        let enabled = c.ready && if search { self.search_verdict().is_ok() } else { c.button.is_some_and(|b| self.toolbar_enabled(b)) };
        let spot = if c.button.is_some() { Spot::Button } else { Spot::Under };
        let action = if search { Action::Search } else { c.button.map_or(Action::Nothing, |b| Action::Press(Target::Toolbar(b))) };
        // The box, or the magnifier that stands for it in a collapsed or narrow title bar.
        let element = if search { self.search_element() } else { c.element };
        Tip { key: c.key, enabled, action, element: element.to_owned(), spot }
    }

    fn file_tips(&self) -> Vec<Tip> {
        crate::backstage::rail_keys()
            .into_iter()
            .filter(|(_, key)| !key.is_empty())
            .map(|(label, key)| {
                // An entry that opens a page with keys of its own goes on to them; any other does what it does, and the boxes go.
                let page = [BackstagePage::New, BackstagePage::Open, BackstagePage::Print].into_iter().find(|page| page.name() == label);
                let action = page.map_or(Action::Press(Target::Rail(label)), |page| Action::Page { entry: label, page });
                Tip { key, enabled: self.rail_entry_enabled(label), action, element: format!("backstage.{label}"), spot: Spot::Rail }
            })
            .chain(FILE_CHROME.iter().map(|c| self.chrome_tip(c)))
            .collect()
    }

    /// The boxes of a page of the File view: on its twins of the reference's controls only, as the frame drew them.
    fn page_tips(&self, page: BackstagePage) -> Vec<Tip> {
        match page {
            // The other headings, and a template's own screen, have none.
            BackstagePage::New if self.ui.new_page.tab == NewTab::Featured && self.ui.new_page.detail.is_none() => self.new_tips(),
            BackstagePage::Open => self.open_tips(),
            BackstagePage::Print => PRINT_KEYS.iter().filter_map(|(element, key, focus)| self.control_tip_of(element, key, *focus)).collect(),
            BackstagePage::New | BackstagePage::Home | BackstagePage::Info => Vec::new(),
        }
    }

    /// The box with `key` on the control drawn as `element`, if the frame drew it.
    fn control_tip_of(&self, element: &str, key: &'static str, focus: bool) -> Option<Tip> {
        self.ui.keytips.rows.iter().find(|row| row.element == element).map(|row| page_box(row, key, focus))
    }

    /// The search box and its magnifier, the Blank drawing and Basic Diagram tiles, then the next tiles of the gallery by their place.
    fn new_tips(&self) -> Vec<Tip> {
        let mut tips: Vec<Tip> = NEW_SEARCH.iter().filter_map(|(element, key, focus)| self.control_tip_of(element, key, *focus)).collect();
        tips.extend(NEW_TILES.iter().filter_map(|(element, key)| self.control_tip_of(element, key, false)));
        let others =
            self.ui.keytips.rows.iter().filter(|row| row.element.starts_with("backstage.tile.") && !NEW_TILES.iter().any(|(e, _)| *e == row.element));
        tips.extend(others.zip(MORE_TILE_KEYS).map(|(row, key)| page_box(row, key, false)));
        tips
    }

    /// The places and the Drawings tab, then the drawings of the list by their place, the favourites first as they are listed.
    fn open_tips(&self) -> Vec<Tip> {
        let mut tips: Vec<Tip> = OPEN_KEYS.iter().filter_map(|(element, key)| self.control_tip_of(element, key, false)).collect();
        let listed =
            self.ui.keytips.rows.iter().filter(|row| row.element.starts_with("open.favorites.row.") || row.element.starts_with("open.recent.row."));
        tips.extend(listed.zip(RECENT_KEYS).map(|(row, key)| page_box(row, key, false)));
        tips
    }

    /// Whether the sub-menu of the menu's row `row` is on the screen: this frame drew one of its rows, a row of the list it makes (the rule sets), or its palette.
    fn sub_menu_drawn(&self, row: &Ctl) -> bool {
        row.items.iter().any(|sub| self.drawn_element(&format!("menu.{}", sub.id)).is_some())
            || (row.body != Body::None && self.drew_under(&format!("menu.{}.", row.id)))
            || row.palette.is_some_and(|palette| self.drawn_element(&format!("palette.{}.more", palette.key)).is_some())
    }

    /// The controls of the groups drawn in full, their launchers too, and the buttons of the folded ones.
    fn tab_tips(&self, tab: &'static spec::Tab) -> Vec<Tip> {
        let folded = &self.ui.keytips.folded;
        let mut tips: Vec<Tip> = Vec::new();
        for group in tab.groups {
            if folded.contains(&group.id) {
                if !group.key.is_empty() {
                    tips.push(Tip {
                        key: group.key,
                        enabled: true,
                        action: Action::Card { group: group.id },
                        element: format!("ribbon.{}.fold.{}", tab.label, group.id),
                        spot: Spot::Button,
                    });
                }
            } else {
                tips.extend(keyed_controls(group).map(|c| self.keytip_of(tab, c)));
            }
        }
        tips
    }

    /// The controls of the card of the folded group `group`.
    fn card_tips(&self, tab: &'static spec::Tab, group: &str) -> Vec<Tip> {
        tab.groups.iter().filter(|g| g.id == group).flat_map(keyed_controls).map(|c| self.keytip_of(tab, c)).collect()
    }

    fn keytip_of(&self, tab: &'static spec::Tab, ctl: &'static Ctl) -> Tip {
        let action = if opens_menu(ctl) { Action::Menu { id: ctl.id } } else { Action::Press(Target::Control { tab: tab.label, id: ctl.id }) };
        Tip {
            key: ctl.key,
            enabled: self.keytip_enabled(ctl),
            action,
            element: format!("ribbon.{}.{}", tab.label, ctl.id),
            spot: if ctl.kind == Kind::Combo { Spot::Under } else { Spot::Button },
        }
    }

    /// Whether a control's key can do something now. A split button's key opens its menu, so it is the menu that must have a row to use.
    fn keytip_enabled(&self, ctl: &Ctl) -> bool {
        if ctl.kind == Kind::Split && ctl.command.is_some() { ctl.items.iter().any(|item| ctl_enabled(self, item)) } else { ctl_enabled(self, ctl) }
    }

    /// Whether the level still stands now that the frame is drawn: what it belongs to is still on the screen.
    fn level_stands(&self, ctx: &Context, level: Level, seen: TabContext) -> bool {
        let file_open = self.ui.backstage.is_some();
        match level {
            Level::File => return file_open,
            Level::Page(page) => return self.ui.backstage == Some(page),
            _ => {}
        }
        // A tab's body shows when the ribbon is not collapsed, or over the page.
        let body = |tab: &str| self.ui.tab == tab && (!self.ui.ribbon_collapsed || self.keytips_overlay() == Some(tab));
        let there = match level {
            Level::First => true,
            Level::File | Level::Page(_) => false,
            Level::Tab(tab) => body(tab),
            Level::Card { tab, .. } => body(tab) && self.open_fold_card(ctx).is_some(),
            // The menu was chosen from, or closed by something else.
            Level::Menu { card, .. } => egui::Popup::is_any_open(ctx) && (card.is_none() || self.open_fold_card(ctx).is_some()),
        };
        // A contextual tab's object is gone: an undo, a timer, a command.
        there && !file_open && !object_gone(seen, self.tab_context())
    }

    /// The body over the page folds away when the boxes, a menu of it and a press on it are all gone.
    fn expire_overlay(&mut self, ctx: &Context) {
        let Some(tab) = self.ui.keytips.overlay else { return };
        let body = self.ui.ribbon_body;
        let pressing = ctx.input(|i| i.pointer.any_down() && i.pointer.press_origin().is_some_and(|p| body.is_some_and(|r| r.contains(p))));
        let wanted = self.ui.keytips.open.is_some() || self.menu_open(ctx) || pressing;
        if !(self.ui.ribbon_collapsed && self.ui.backstage.is_none() && self.ui.tab == tab && wanted) {
            self.ui.keytips.overlay = None;
            ctx.request_repaint();
        }
    }

    /// Draws the boxes over the window, after everything else, and records each as `keytip.<key>`.
    pub(crate) fn paint_keytips(&mut self, ctx: &Context, t: &Tokens) {
        if std::mem::take(&mut self.ui.keytips.drop_menus) {
            self.close_menus(ctx);
        }
        if !self.keytips_possible() {
            self.close_keytips();
        }
        if let Some((level, seen)) = self.ui.keytips.open.as_ref().map(|open| (open.level, open.seen))
            && !self.level_stands(ctx, level, seen)
        {
            self.close_keytips();
        }
        self.expire_overlay(ctx);
        let Some(open) = &self.ui.keytips.open else { return };
        let (level, typed) = (open.level, open.typed.clone());
        if let Level::Menu { tab, control, .. } = level {
            self.ui.keytips.menu = self.deepest_menu(tab, control);
        }
        let screen = ctx.content_rect();
        let font = theme::font_strong(BOX_FONT);
        let mut shown = Vec::new();
        for tip in self.tips(level).into_iter().filter(|tip| tip.key.starts_with(&typed)) {
            // A control that this frame did not draw, or drew outside the window, has no box.
            let Some(anchor) = self.drawn_element(&tip.element).filter(|r| screen.contains(r.center())) else { continue };
            let text = ctx.fonts_mut(|f| f.layout_no_wrap(tip.key.to_owned(), font.clone(), t.keytip_text).size().x);
            let size = vec2((text + 2.0 * BOX_PAD).max(BOX_H), BOX_H);
            shown.push((tip.key, tip.enabled, desired(anchor, size, tip.spot)));
        }
        let places = arrange(&shown.iter().map(|(.., r)| *r).collect::<Vec<_>>(), screen);
        let painter = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::unique("keytips")));
        for ((key, enabled, _), place) in shown.into_iter().zip(places) {
            // A control that cannot be used keeps its box, greyed: its characters in the disabled label colour.
            let ink = if enabled { t.keytip_text } else { t.text_disabled };
            painter.rect(place, CornerRadius::same(2), t.keytip_fill, Stroke::new(1.0, t.input_border), StrokeKind::Inside);
            painter.text(place.center(), Align2::CENTER_CENTER, key, font.clone(), ink);
            self.note(format!("keytip.{key}"), place, enabled);
        }
    }
}

/// The size of a box's letters, in points: about a small button's label.
const BOX_FONT: f32 = 11.5;
/// A box's height, and its least width.
const BOX_H: f32 = 15.0;
/// The room beside the letters in a box.
const BOX_PAD: f32 = 4.0;
/// A button at least this tall is a large one: its icon is over its caption.
const LARGE_H: f32 = 40.0;
/// How far from the left edge of a small button with a caption the middle of its icon is.
const ICON_MIDDLE: f32 = 14.0;
/// How far below a large button's lower edge its box reaches, so that it stays off the caption.
const LARGE_DROP: f32 = 3.0;
/// How far below the middle of a menu's row its box sits, so that the row's icon still shows.
const ROW_DROP: f32 = 3.0;
/// A rail entry at least this tall has room under its caption for its box.
const RAIL_ROOMY_H: f32 = 58.0;
/// Where the box of a short rail entry stands: this far right of the middle, and below the top (beside the icon).
const RAIL_BESIDE_ICON: Vec2 = vec2(24.0, 19.0);
/// The rows above and below its own that a box tries when its own row is full.
const ROWS_TRIED: [f32; 5] = [0.0, 1.0, -1.0, 2.0, -2.0];

/// Where a box of `size` points wants to be on its control `anchor`.
fn desired(anchor: Rect, size: Vec2, spot: Spot) -> Rect {
    let bottom_middle = pos2(anchor.center().x, anchor.max.y + LARGE_DROP - size.y / 2.0);
    let centre = match spot {
        Spot::Tab | Spot::Under => pos2(anchor.center().x, anchor.max.y),
        Spot::Rail if anchor.height() >= RAIL_ROOMY_H => bottom_middle,
        Spot::Rail => pos2(anchor.center().x + RAIL_BESIDE_ICON.x, anchor.min.y + RAIL_BESIDE_ICON.y),
        Spot::Row => pos2(anchor.min.x + ICON_MIDDLE, anchor.center().y + ROW_DROP),
        Spot::Button if anchor.height() >= LARGE_H => bottom_middle,
        // A small button: over its lower half, under its icon. A button wider than it is tall has its icon at the left.
        Spot::Button => {
            let wide = anchor.width() > anchor.height() + 8.0;
            let x = if wide { anchor.min.x + ICON_MIDDLE } else { anchor.center().x };
            pos2(x, anchor.center().y + size.y / 2.0)
        }
    };
    Rect::from_center_size(centre, size)
}

/// The boxes moved so that none covers another and none leaves `screen`. Each box in turn keeps its place if it is free, else goes past the boxes in its way, to
/// the right and then to the left, in its own row and then in the rows next to it. The work is bounded by the number of boxes.
fn arrange(wanted: &[Rect], screen: Rect) -> Vec<Rect> {
    let mut placed: Vec<Rect> = Vec::with_capacity(wanted.len());
    for want in wanted {
        let start = inside(*want, screen);
        let free = ROWS_TRIED.iter().find_map(|row| {
            let r = inside(start.translate(vec2(0.0, row * (start.height() + 1.0))), screen);
            slide(r, &placed, screen, true).or_else(|| slide(r, &placed, screen, false))
        });
        // No free place at all: the window is smaller than its boxes. The box stays where it wants to be.
        placed.push(free.unwrap_or(start));
    }
    placed
}

/// `r` moved past each box that it covers, one way, while it stays inside `screen`.
fn slide(mut r: Rect, placed: &[Rect], screen: Rect, rightward: bool) -> Option<Rect> {
    for _ in 0..=placed.len() {
        let Some(other) = placed.iter().find(|o| covers(**o, r)) else { return Some(r) };
        let dx = if rightward { other.max.x + 1.0 - r.min.x } else { other.min.x - 1.0 - r.max.x };
        r = r.translate(vec2(dx, 0.0));
        if r.min.x < screen.min.x || r.max.x > screen.max.x {
            return None;
        }
    }
    None
}

fn covers(a: Rect, b: Rect) -> bool {
    a.min.x < b.max.x && b.min.x < a.max.x && a.min.y < b.max.y && b.min.y < a.max.y
}

/// `r` moved inward until it is inside `screen`.
fn inside(r: Rect, screen: Rect) -> Rect {
    let dx = (screen.min.x - r.min.x).max(0.0) + (screen.max.x - r.max.x).min(0.0);
    let dy = (screen.min.y - r.min.y).max(0.0) + (screen.max.y - r.max.y).min(0.0);
    r.translate(vec2(dx, dy))
}

#[cfg(test)]
mod spec_rows;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ribbon::spec::{Group, TabContext, all_tabs, visible_tabs};

    /// The first level's keys that DiaCraft has no control for, so that no key of its own takes them (the first level's table).
    const RESERVED_FIRST: [&str; 1] = ["JP"];
    /// The keys another release channel of the reference gives to a Home group DiaCraft has not.
    const RESERVED_HOME: [&str; 2] = ["AZ", "AQ"];
    /// The File view's boxes of the reference with no DiaCraft entry.
    const RESERVED_FILE: [&str; 2] = ["C", "Z"];
    /// The reference's keys on the two tabs whose solutions DiaCraft does not have all the controls of.
    const RESERVED_ORG_CHART: [&str; 6] = ["SP", "J", "K", "F", "G", "SH"];
    const RESERVED_CROSS_FUNCTIONAL: [&str; 2] = ["B", "Y2"];

    /// The keys that break: two equal ones, or one that is the start of another.
    fn collisions(keys: &[&str]) -> Vec<(String, String)> {
        let mut out = Vec::new();
        for (i, a) in keys.iter().enumerate() {
            for b in keys.iter().skip(i + 1) {
                if a.starts_with(b) || b.starts_with(a) {
                    out.push(((*a).to_owned(), (*b).to_owned()));
                }
            }
        }
        out
    }

    fn assert_well_formed(keys: &[&str], level: &str) {
        for key in keys {
            let ok = (1..=2).contains(&key.len()) && key.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit());
            assert!(ok, "{level}: {key:?} is one or two upper-case letters or digits");
        }
        assert_eq!(collisions(keys), Vec::new(), "{level}: no two keys equal and none the start of another");
    }

    #[test]
    fn a_collision_is_an_equal_key_or_a_key_that_starts_another() {
        assert_eq!(collisions(&["A", "AB", "C", "C", "DE", "DF"]).len(), 2);
    }

    /// The first level in every combination of the tabs that show only sometimes.
    #[test]
    fn no_first_level_holds_two_keys_that_collide() {
        for bits in 0..32u8 {
            let flag = |n: u8| bits & (1 << n) != 0;
            let cx = TabContext { developer: flag(0), org_chart: flag(1), container: flag(2), swimlane: flag(3), sheet: flag(4) };
            let mut keys: Vec<&str> = vec![FILE_KEY];
            keys.extend(visible_tabs(cx).iter().map(|t| t.key).filter(|k| !k.is_empty()));
            keys.extend(CHROME.iter().map(|c| c.key));
            keys.extend(RESERVED_FIRST);
            assert_well_formed(&keys, &format!("first level {cx:?}"));
        }
    }

    /// The tabs' keys: the contextual JC and JS start with J; the Org Chart and Cross-Functional Flowchart tabs take the single letters O and S.
    #[test]
    fn the_first_level_keys_of_the_contextual_tabs_are_the_specs() {
        let all = TabContext { developer: true, org_chart: true, container: true, swimlane: true, sheet: true };
        let keys: Vec<(&str, &str)> = visible_tabs(all).iter().map(|t| (t.label, t.key)).collect();
        assert_eq!(
            keys,
            [
                ("Home", "H"),
                ("Insert", "N"),
                ("Draw", "JI"),
                ("Design", "G"),
                ("Data", "A"),
                ("Process", "P"),
                ("Review", "R"),
                ("View", "W"),
                ("Developer", "L"),
                ("Org Chart", "O"),
                ("Help", "E"),
                ("Cross-Functional Flowchart", "S"),
                ("Container Format", "JC"),
                ("ShapeSheet Design", "JS"),
            ]
        );
    }

    /// The three controls at the right end of the first level, none of which does anything yet, so each box is greyed.
    #[test]
    fn the_right_end_of_the_first_level_is_the_specs() {
        let end: Vec<(&str, &str, bool)> = CHROME.iter().filter(|c| c.key.starts_with('Z')).map(|c| (c.key, c.element, c.ready)).collect();
        assert_eq!(end, [("ZP", "titlebar.account", false), ("ZR", "ribbon.collapse", false), ("ZS", "tab_end.Share", false)]);
    }

    /// The File view's keys, the account's G among them, with the reference's keys that DiaCraft has no entry for.
    #[test]
    fn the_file_views_keys_do_not_collide() {
        let rail = crate::backstage::rail_keys();
        let mut keys: Vec<&str> = rail.iter().map(|(_, k)| *k).filter(|k| !k.is_empty()).collect();
        assert_eq!(FILE_CHROME.iter().map(|c| (c.key, c.element, c.ready)).collect::<Vec<_>>(), [("G", "titlebar.account", false)]);
        keys.extend(FILE_CHROME.iter().map(|c| c.key));
        keys.extend(RESERVED_FILE);
        assert_well_formed(&keys, "File view");
        assert_eq!(
            rail,
            [
                ("Home", "H"),
                ("New", "N"),
                ("Open", "O"),
                ("Info", "I"),
                ("Save", "S"),
                ("Save As", "A"),
                ("Print", "P"),
                ("Export", "E"),
                // Recover Drawings, the desktop's own entry: no spec row gives it a key.
                #[cfg(not(target_arch = "wasm32"))]
                ("Recover", ""),
                ("Account", "D"),
                ("About", "B"),
                ("Feedback", ""),
                ("Options", "T"),
            ]
        );
    }

    /// Every control of a group, its launcher too, the items of its menus apart.
    fn group_controls(group: &'static Group) -> Vec<&'static Ctl> {
        group.top_level().into_iter().chain(group.launcher.iter()).collect()
    }

    /// The controls of the File view's pages carry the keys of the spec's tables.
    #[test]
    fn the_file_pages_controls_carry_the_keys_of_their_rows() {
        assert_eq!(NEW_TILES, [("backstage.tile.blank", "D"), ("backstage.tile.template.basic_diagram", "L")]);
        assert_eq!(NEW_SEARCH, [("backstage.template.search", "S", true), ("backstage.template.search_button", "G", false)]);
        assert_eq!(MORE_TILE_KEYS, ["M1", "M2", "M3", "M4", "M5", "M6", "M7", "M8"]);
        assert_eq!(OPEN_KEYS, [("open.place.Recent", "R"), ("open.place.ThisPC", "C"), ("open.place.Browse", "O"), ("open.tab.Drawings", "Y1")]);
        assert_eq!(RECENT_KEYS, ["Y3", "Y4", "Y5", "Y6", "Y7", "Y8", "Y9"]);
        assert_eq!(
            PRINT_KEYS.map(|(element, key, _)| (element, key)),
            [
                ("print.start", "P"),
                ("print.copies", "N"),
                ("print.printer", "I"),
                ("print.from", "H"),
                ("print.to", "J"),
                ("print.collate", "C"),
                ("print.page_setup", "G"),
                ("print.headerFooter", "E"),
                ("print.fit", "W"),
            ]
        );
    }

    /// No page of the File view holds two keys that collide, the reference's keys DiaCraft has no control for among them.
    #[test]
    fn no_file_page_holds_two_keys_that_collide() {
        const RESERVED_NEW: [&str; 3] = ["Y1", "Y2", "Y3"];
        const RESERVED_OPEN: [&str; 7] = ["A", "Y2", "K", "S1", "S2", "S3", "S4"];
        const RESERVED_PRINT: [&str; 9] = ["R", "A", "T", "O", "L", "Z", "V", "X", "Y1"];
        let new: Vec<&str> = NEW_SEARCH
            .iter()
            .map(|(_, key, _)| *key)
            .chain(NEW_TILES.iter().map(|(_, key)| *key))
            .chain(MORE_TILE_KEYS)
            .chain(RESERVED_NEW)
            .collect();
        assert_well_formed(&new, "the New page");
        let open: Vec<&str> = OPEN_KEYS.iter().map(|(_, key)| *key).chain(RECENT_KEYS).chain(RESERVED_OPEN).collect();
        assert_well_formed(&open, "the Open page");
        let print: Vec<&str> = PRINT_KEYS.iter().map(|(_, key, _)| *key).chain(RESERVED_PRINT).collect();
        assert_well_formed(&print, "the Print page");
    }

    /// Each tab's controls with its groups' keys, counting the keys of the reference's that DiaCraft has no control for.
    #[test]
    fn no_tab_holds_two_keys_that_collide_with_its_groups_keys() {
        for tab in all_tabs() {
            let mut keys: Vec<&str> = tab.groups.iter().flat_map(group_controls).map(|c| c.key).chain(tab.groups.iter().map(|g| g.key)).collect();
            keys.retain(|k| !k.is_empty());
            match tab.label {
                "Home" => keys.extend(RESERVED_HOME),
                "Org Chart" => keys.extend(RESERVED_ORG_CHART),
                "Cross-Functional Flowchart" => keys.extend(RESERVED_CROSS_FUNCTIONAL),
                _ => {}
            }
            assert_well_formed(&keys, tab.label);
        }
    }

    /// Every menu the ribbon has but Developer's, which shows no boxes: the control or row that opens it, a sub-menu's too.
    fn all_menus() -> Vec<&'static Ctl> {
        fn add(ctl: &'static Ctl, out: &mut Vec<&'static Ctl>) {
            if !ctl.items.is_empty() || ctl.palette.is_some() {
                out.push(ctl);
            }
            for item in ctl.items {
                add(item, out);
            }
        }
        let mut out = Vec::new();
        for tab in all_tabs().into_iter().filter(|t| t.label != spec::DEVELOPER_TAB) {
            for group in tab.groups {
                for ctl in group_controls(group) {
                    add(ctl, &mut out);
                }
            }
        }
        out
    }

    /// Each row of each menu carries exactly the key of its row in the spec's table, a row the table does not name none, and each palette its rows' keys.
    #[test]
    fn each_menu_item_carries_the_key_of_its_row() {
        let menus = all_menus();
        let mut named = Vec::new();
        for menu in &menus {
            let rows = spec_rows::MENUS.iter().find(|(id, _)| *id == menu.id).map_or(&[][..], |(_, rows)| *rows);
            for item in menu.items {
                let want = rows.iter().find(|(id, _)| *id == item.id).map_or("", |(_, key)| *key);
                assert_eq!(item.key, want, "{} {}", menu.id, item.id);
                named.push((menu.id, item.id));
            }
            let keys: Vec<&str> = menu.palette.map_or_else(Vec::new, |p| palette_rows(p).into_iter().map(|(_, key)| key).collect());
            let want = spec_rows::PALETTES.iter().find(|(id, _)| *id == menu.id).map_or(&[][..], |(_, keys)| *keys);
            assert_eq!(keys, want, "{}'s palette", menu.id);
        }
        for (menu, rows) in spec_rows::MENUS {
            for (item, _) in *rows {
                assert!(named.contains(&(*menu, *item)), "the table's row {menu} {item} is no row of a menu");
            }
        }
        for (menu, _) in spec_rows::PALETTES {
            assert!(menus.iter().any(|m| m.id == *menu && m.palette.is_some()), "{menu} has no palette");
        }
    }

    /// No open menu or sub-menu holds two keys that collide, its palette's keys and the reference's keys it has no row for among them.
    #[test]
    fn no_open_menu_holds_two_keys_that_collide() {
        fn reserved(id: &str) -> Vec<&'static str> {
            spec_rows::RESERVED_MENUS.iter().filter(|(menu, _)| *menu == id).flat_map(|(_, keys)| keys.iter().copied()).collect()
        }
        for menu in all_menus() {
            let mut keys: Vec<&str> = menu.items.iter().map(|i| i.key).filter(|k| !k.is_empty()).collect();
            keys.extend(menu.palette.into_iter().flat_map(palette_rows).map(|(_, key)| key));
            keys.extend(reserved(menu.id));
            assert_well_formed(&keys, menu.id);
        }
        // A menu with no row yet keeps the reference's keys apart all the same.
        for (menu, keys) in spec_rows::RESERVED_MENUS {
            assert_well_formed(keys, menu);
        }
    }

    /// Each tab's controls carry exactly the keys of the spec's tables, a group its fold key, and an `unknown` row none.
    #[test]
    fn each_control_carries_the_key_of_its_row() {
        assert_eq!(all_tabs().len(), spec_rows::TABS.len(), "a table for every tab");
        for (label, groups) in spec_rows::TABS {
            let tab = spec::tab_by_label(label).unwrap_or_else(|| panic!("the {label} tab"));
            assert_eq!(
                tab.groups.iter().map(|g| g.label).collect::<Vec<_>>(),
                groups.iter().map(|(c, ..)| *c).collect::<Vec<_>>(),
                "{label}'s groups"
            );
            for (group, (caption, key, rows)) in tab.groups.iter().zip(*groups) {
                assert_eq!(group.key, *key, "{label} {caption}: the key of the folded group");
                let mut got: Vec<String> = group_controls(group).iter().map(|c| format!("{} {}", c.id, c.key)).collect();
                let mut want: Vec<String> = rows.iter().map(|(id, key)| format!("{id} {key}")).collect();
                got.sort_unstable();
                want.sort_unstable();
                assert_eq!(got, want, "{label} {caption}");
            }
        }
    }

    /// The spot checks.
    #[test]
    fn the_spot_checks_of_the_spec_hold() {
        let key = |tab: &str, id: &str| {
            let tab = spec::tab_by_label(tab).expect("the tab");
            tab.groups.iter().flat_map(group_controls).find(|c| c.id == id).map(|c| c.key)
        };
        assert_eq!(key("Home", "FontSize"), Some("FS"));
        assert_eq!(key("Home", "FontDialog"), Some("FN"));
        assert_eq!(key("Design", "PageSetupPageDialog"), Some("SB"));
        assert_eq!(key("ShapeSheet Design", "ShapeSheetInsertRow"), Some("N"));
        assert_eq!(key("ShapeSheet Design", "ShapeSheetDeleteRow"), Some("C"));
        assert_eq!(key("Insert", "BlankPageInsertMenu"), Some("N1"));
        assert_eq!(key("Insert", "IconInsertFromFile"), Some("NS"));
        assert_eq!(key("Org Chart", "OrgChartFitToPage"), Some("B"));
        assert_eq!(key("Org Chart", "OrgChartArrangeSubordinates"), Some("LA"));
        assert_eq!(key("Org Chart", "OrgChartCardStyles"), Some("C"));
        assert_eq!(key("Cross-Functional Flowchart", "InsertSwimlane"), Some("Y1"));
        let workflow = spec::tab_by_label("Process").expect("Process").groups.iter().find(|g| g.label == "SharePoint Workflow");
        assert_eq!(workflow.map(|g| g.key), Some("ZW"));
        let row = |menu: &str, item: &str| {
            all_menus().into_iter().find(|m| m.id == menu).and_then(|m| m.items.iter().find(|i| i.id == item)).map(|i| i.key)
        };
        assert_eq!(row("PasteMenu", "PasteDuplicate"), Some("L"));
        assert_eq!(row("LineColorGallery", "LineWeightGallery"), Some("W"));
        assert_eq!(row("LineArrowsGallery", "DecorativeBeginMenu"), Some("DB"));
        assert_eq!(row("ObjectEffectSoftEdgesGallery", "SoftEdgesMoreOptions"), Some("S"));
    }

    fn screen() -> Rect {
        Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, 100.0))
    }

    fn apart_and_inside(boxes: &[Rect]) {
        for (i, a) in boxes.iter().enumerate() {
            assert!(screen().contains_rect(*a), "{a:?} is inside the window");
            for b in boxes.iter().skip(i + 1) {
                assert!(!covers(*a, *b), "{a:?} and {b:?} do not cover each other");
            }
        }
    }

    #[test]
    fn a_box_that_wants_a_free_place_keeps_it() {
        let want = Rect::from_min_size(pos2(20.0, 20.0), vec2(15.0, 15.0));
        assert_eq!(arrange(&[want], screen()), [want]);
    }

    #[test]
    fn boxes_that_want_one_place_do_not_cover_each_other() {
        let want = Rect::from_min_size(pos2(50.0, 40.0), vec2(20.0, 15.0));
        let placed = arrange(&[want; 12], screen());
        assert_eq!(placed.len(), 12);
        apart_and_inside(&placed);
    }

    #[test]
    fn a_box_past_an_edge_moves_inward() {
        let outside = [
            Rect::from_min_size(pos2(-8.0, -8.0), vec2(15.0, 15.0)),
            Rect::from_min_size(pos2(195.0, 95.0), vec2(15.0, 15.0)),
            Rect::from_min_size(pos2(196.0, 96.0), vec2(15.0, 15.0)),
        ];
        apart_and_inside(&arrange(&outside, screen()));
    }

    #[test]
    fn a_window_too_small_for_its_boxes_still_places_each_once() {
        let tiny = Rect::from_min_size(pos2(0.0, 0.0), vec2(10.0, 10.0));
        let want = Rect::from_min_size(pos2(0.0, 0.0), vec2(15.0, 15.0));
        assert_eq!(arrange(&[want; 4], tiny).len(), 4);
    }

    #[test]
    fn each_spot_places_its_box_where_the_rule_says() {
        let size = vec2(15.0, 15.0);
        let large = Rect::from_min_size(pos2(10.0, 40.0), vec2(44.0, 70.0));
        let b = desired(large, size, Spot::Button);
        assert_eq!((b.center().x, b.max.y), (large.center().x, large.max.y + LARGE_DROP));
        let labelled = Rect::from_min_size(pos2(10.0, 40.0), vec2(80.0, 23.0));
        let b = desired(labelled, size, Spot::Button);
        assert_eq!((b.center().x, b.min.y), (labelled.min.x + ICON_MIDDLE, labelled.center().y));
        let square = Rect::from_min_size(pos2(10.0, 40.0), vec2(24.0, 23.0));
        assert_eq!(desired(square, size, Spot::Button).center().x, square.center().x);
        for spot in [Spot::Tab, Spot::Under] {
            assert_eq!(desired(labelled, size, spot).center(), pos2(labelled.center().x, labelled.max.y));
        }
    }
}

#[cfg(kani)]
mod kani_k23;
