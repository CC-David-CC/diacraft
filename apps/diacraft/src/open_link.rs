//! The desktop's opening of a web or mail address: `url::Url` reads every address, and `webbrowser` then starts the system's browser with the text `Url` wrote.
//! The window checks the address first (`diacraft_engine::draw::links::check_opening`) and calls this on a thread of its own (`diacraft_ui_egui`'s `link_open`).
//!
//! **Why `Url` comes first.** `webbrowser::open` takes a text it cannot parse for the path of a file, joined to the folder the program was started in, and hands that to the browser:
//! `https://[bad/../../../../../etc/hosts` would open a local file. So a text that does not parse is refused here, in words, and no path is ever made of it. The checks on the text as it is
//! given come before `Url`'s reading, since `Url` reads `\` as `/`, drops tabs and newlines and trims the ends.
//!
//! **What webbrowser starts** (1.2.8, read, not run). Every address, `mailto` and `ftp` ones too, goes to the default **web browser**, which does what it does with it. On Windows it is the
//! command of the `http` protocol, on macOS the application that opens `https`, and on Linux `$BROWSER`, else the desktop file of `xdg-settings get default-web-browser`, else the desktop's own
//! opener (`gio`, `kde-open`, `exo-open`), else `x-www-browser`. It answers an error when it finds none or cannot start it. It cannot say what the browser did with the address.
//!
//! **The browser comes to the front** (Linux). A Wayland compositor lets the browser take the front only with the activation token the window got for the click, which the
//! browser reads from `XDG_ACTIVATION_TOKEN` (X11: `DESKTOP_STARTUP_ID`). `webbrowser` takes no environment, and setting this process's own is unsafe code and unsafe beside other
//! threads. So with a token the program is started again as a short **helper** ([`HELPER_ARGUMENT`], [`run_helper`]) with the two variables in its environment and in no other: the helper
//! checks the address again by the window's rules and calls the same `webbrowser`, and the browser it starts inherits them. The choice of browser is the same as without. With no token,
//! or a helper that cannot be started or ends as it should not, `webbrowser` is called in this process, as before.

use std::sync::Arc;

#[cfg(target_os = "linux")]
use std::{
    ffi::OsString,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
};

#[cfg(target_os = "linux")]
use diacraft_engine::draw::links::check_opening;
use diacraft_engine::draw::links::{MAX_OPEN_BYTES, OPEN_SCHEMES};
use diacraft_ui_egui::{FileOpener, OpenError, UrlOpener};

/// The text `webbrowser` is handed for `url`: `url` as `url::Url` reads and writes it. Refused in words: an address longer than [`MAX_OPEN_BYTES`] (as given or as written), one with a space,
/// a control character or a backslash, one `Url` does not read, a scheme not in [`OPEN_SCHEMES`], and a web or FTP address with no host.
pub fn address_to_hand_over(url: &str) -> Result<String, String> {
    let too_long = || format!("it is longer than {MAX_OPEN_BYTES} bytes");
    if url.len() > MAX_OPEN_BYTES {
        return Err(too_long());
    }
    if url.chars().any(|c| c.is_control() || c.is_whitespace() || c == '\\') {
        return Err("it holds a space, a control character or a backslash".to_owned());
    }
    let parsed = read_listed(url)?;
    let written = parsed.as_str().to_owned();
    if written.len() > MAX_OPEN_BYTES {
        return Err(too_long());
    }
    // The text handed on is read once more: what is handed on is what was read, of the same scheme.
    let again = read_listed(&written)?;
    if again.scheme() != parsed.scheme() || again.as_str() != written {
        return Err("it reads as another address once it is written".to_owned());
    }
    Ok(written)
}

/// `text` as `Url` reads it, when it is an address of the list that names a host (a mail address names none).
fn read_listed(text: &str) -> Result<url::Url, String> {
    let url = url::Url::parse(text).map_err(|e| format!("it is not an address a browser reads ({e})"))?;
    let scheme = url.scheme();
    if !OPEN_SCHEMES.contains(&scheme) {
        return Err(format!("it is a {scheme} address, and only web, FTP and mail addresses are opened"));
    }
    if scheme != "mailto" && url.host_str().is_none_or(str::is_empty) {
        return Err("it names no host".to_owned());
    }
    Ok(url)
}

/// What an opener hands on once `url` has read an address.
#[derive(Clone, Copy, Debug)]
pub struct Handover<'a> {
    /// The address as the window gave it: the helper reads it again by the same rules.
    pub address: &'a str,
    /// The text `url` wrote: what the browser is handed.
    pub written: &'a str,
    /// The activation token the window got for this click (Linux), if any.
    pub token: Option<&'a str>,
}

/// The window's opener: the address read by `url`, then the system's browser started by `webbrowser` (on Linux, with the click's activation token, through the helper).
pub fn opener() -> UrlOpener {
    opener_with(start_browser)
}

/// What shows a web page DiaCraft wrote in the browser (the Save as Web Page card's Open in browser after saving): `webbrowser` is handed a `file:` address that `url`
/// makes from **the path the window wrote**, never from text of a drawing. Refused in words: a path that is not absolute, one that does not end in `.html` or `.htm`, one that is not a
/// regular file (a link is not followed), and one `url` cannot make an address of. This is not [`opener`]: that one follows only the addresses a click on a drawing follows.
pub fn file_opener() -> FileOpener {
    Arc::new(|path: &std::path::Path| {
        let address = file_address(path).map_err(OpenError::Refused)?;
        open_here(&address).map_err(OpenError::NotStarted)
    })
}

/// The `file:` address of the web page at `path`, or why there is none.
pub fn file_address(path: &std::path::Path) -> Result<String, String> {
    let page = path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("html") || e.eq_ignore_ascii_case("htm"));
    if !page {
        return Err("the file is not a web page".to_owned());
    }
    if !path.is_absolute() {
        return Err("the file's place is not a full path".to_owned());
    }
    // The file DiaCraft has just written: a plain file, not a link to another.
    let meta = std::fs::symlink_metadata(path).map_err(|_| "the file is not there".to_owned())?;
    if !meta.is_file() {
        return Err("the file is not a plain file".to_owned());
    }
    let url = url::Url::from_file_path(path).map_err(|()| "the file's place is not one a browser can be given".to_owned())?;
    let address = url.as_str().to_owned();
    if address.len() > MAX_OPEN_BYTES.saturating_mul(2) || !address.starts_with("file:///") {
        return Err("the file's address is not one a browser can be given".to_owned());
    }
    Ok(address)
}

/// With a token, the helper; else `webbrowser` in this process.
#[cfg(target_os = "linux")]
fn start_browser(handover: Handover<'_>) -> Result<(), String> {
    start_with_token(handover, std::env::current_exe(), |command| command.status().map(|status| status.code()), open_here)
}

/// Only Linux has the token: `webbrowser`, as given.
#[cfg(not(target_os = "linux"))]
fn start_browser(handover: Handover<'_>) -> Result<(), String> {
    open_here(handover.written)
}

/// `webbrowser` in this process.
fn open_here(url: &str) -> Result<(), String> {
    webbrowser::open(url).map_err(|e| e.to_string())
}

/// An opener that reads the address as [`address_to_hand_over`] does and hands it to `open`, which starts the browser (a test gives its own).
pub fn opener_with(open: impl Fn(Handover<'_>) -> Result<(), String> + Send + Sync + 'static) -> UrlOpener {
    Arc::new(move |url, token| {
        let written = address_to_hand_over(url).map_err(OpenError::Refused)?;
        open(Handover { address: url, written: &written, token }).map_err(OpenError::NotStarted)
    })
}

/// The argument that starts DiaCraft as the helper that opens one address (Linux).
#[cfg(target_os = "linux")]
pub const HELPER_ARGUMENT: &str = "--internal-open-address";
/// The helper's exit status when it started no browser.
#[cfg(target_os = "linux")]
pub const HELPER_NOT_STARTED: u8 = 3;
/// The helper's exit status when it refused the address or its arguments.
#[cfg(target_os = "linux")]
pub const HELPER_REFUSED: u8 = 4;

/// The command that starts the helper: the program again, with the address as the window gave it, and the token in its environment and in no other.
#[cfg(target_os = "linux")]
pub fn helper_command(program: &Path, address: &str, token: &str) -> Command {
    let mut command = Command::new(program);
    command.arg(HELPER_ARGUMENT).arg(address).env("XDG_ACTIVATION_TOKEN", token).env("DESKTOP_STARTUP_ID", token);
    command
}

/// Opens the address of `handover` with its token handed to the browser: `launch` starts the helper (`program` is this program) and answers its exit status. With no token, and with a helper
/// that cannot be started or ends in a way it should not, `open_here` opens it in this process, as before. A helper that started no browser is not tried again.
#[cfg(target_os = "linux")]
pub fn start_with_token(
    handover: Handover<'_>,
    program: std::io::Result<PathBuf>,
    launch: impl FnOnce(&mut Command) -> std::io::Result<Option<i32>>,
    open_here: impl FnOnce(&str) -> Result<(), String>,
) -> Result<(), String> {
    let Some(token) = handover.token.filter(|token| !token.is_empty()) else {
        return open_here(handover.written);
    };
    let ended = program.and_then(|program| launch(&mut helper_command(&program, handover.address, token)));
    match ended {
        Ok(Some(0)) => return Ok(()),
        Ok(Some(code)) if code == i32::from(HELPER_NOT_STARTED) => return Err("the link helper started no browser".to_owned()),
        Ok(code) => log::warn!("the link helper ended with the status {code:?}: the address is opened by this process"),
        Err(e) => log::warn!("the link helper could not be started: {e}: the address is opened by this process"),
    }
    open_here(handover.written)
}

/// The helper's whole work, when `args` (the program's, without its name) ask for it: the first is [`HELPER_ARGUMENT`] and the one after it the address. → its exit status, or `None`
/// when they do not ask. The address passes the window's checks again ([`check_opening`], then [`address_to_hand_over`]), so starting the program with the argument opens nothing the
/// window would refuse; what `open` is handed is what `url` wrote. It reads and writes nothing else.
#[cfg(target_os = "linux")]
pub fn run_helper(args: impl IntoIterator<Item = OsString>, open: impl FnOnce(&str) -> Result<(), String>, mut err: impl Write) -> Option<u8> {
    let mut args = args.into_iter();
    if args.next()?.to_str() != Some(HELPER_ARGUMENT) {
        return None;
    }
    // Standard error may be closed: there is nobody to tell then.
    let mut say = |words: String| {
        let _ = writeln!(err, "diacraft: {words}");
    };
    let (Some(address), None) = (args.next().and_then(|address| address.into_string().ok()), args.next()) else {
        say(format!("The address was not opened: {HELPER_ARGUMENT} takes one address."));
        return Some(HELPER_REFUSED);
    };
    let written = match check_opening(&address).and_then(|()| address_to_hand_over(&address)) {
        Ok(written) => written,
        Err(why) => {
            say(format!("The address was not opened: {why}."));
            return Some(HELPER_REFUSED);
        }
    };
    match open(&written) {
        Ok(()) => Some(0),
        Err(why) => {
            say(format!("No web browser could be started: {why}"));
            Some(HELPER_NOT_STARTED)
        }
    }
}

/// `main`'s first step: [`run_helper`] with `webbrowser`, which answers `None` for every other start. A panic is a browser that was not started.
#[cfg(target_os = "linux")]
pub fn run_as_helper(args: impl IntoIterator<Item = OsString>) -> Option<u8> {
    diacraft_engine::guard::catch_panic(|| run_helper(args, open_here, std::io::stderr())).unwrap_or(Some(HELPER_NOT_STARTED))
}
