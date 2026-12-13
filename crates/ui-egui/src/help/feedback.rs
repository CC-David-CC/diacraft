//! `app.feedback`: a new issue of the public repository with the version, the release, the system and the
//! display language filled in. The program sends nothing: the person reads and edits the page, and files the issue or not.
//!
//! The body says which program it is and holds a heading under which the person writes. A line break in an address is refused everywhere else (a link of a drawing is one
//! line), so the engine's last check takes it only in the shape this address has (`diacraft_engine::draw::links::check_opening`). Like every address, it is opened for a
//! person's click only: a program's call answers it and opens nothing unless the program was started with `--automation-open-links`.

use diacraft_engine::{EngineError, Result};
use egui::os::OperatingSystem;
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;

/// The id of the command.
pub(crate) const ID: &str = "app.feedback";

/// The heading the person writes under.
const HEADING: &str = "What happened, or what you would like";

/// The display language of the window. DiaCraft's words are English until it has translations.
const LANGUAGE: &str = "English";

/// The system the program runs on, as a person says it.
fn system(os: OperatingSystem, web: bool) -> String {
    let system = match os {
        OperatingSystem::Mac => "macOS",
        OperatingSystem::Windows => "Windows",
        OperatingSystem::Nix => "Linux",
        _ => "another system",
    };
    if web { format!("web browser on {system}") } else { system.to_owned() }
}

/// The body of a report: which program on which system in which language, and the heading.
fn body(version: &str, release: &str, system: &str, language: &str) -> String {
    format!("DiaCraft {version} ({release}), {system}, {language}\n\n### {HEADING}\n\n")
}

impl DiacraftApp {
    /// The address of a report for this program as it runs: the system is the one the window was last drawn for, and the build's own before the first frame.
    pub(crate) fn feedback_address(&self) -> String {
        let os = self.ui.help.os.unwrap_or_else(OperatingSystem::from_target_os);
        let report = body(env!("CARGO_PKG_VERSION"), &self.build_info().git, &system(os, self.in_browser()), LANGUAGE);
        diacraft_help::url::feedback_url(&report)
    }

    /// `app.feedback {open?}`: the address of a report, opened in the browser for a person unless `open` is false. → `{url, opened, note?}`.
    pub(crate) fn feedback_command(&mut self, p: &Map<String, Value>) -> Result<Value> {
        let open = match p.get("open") {
            None | Some(Value::Null) => true,
            Some(Value::Bool(open)) => *open,
            Some(_) => return Err(EngineError::BadParams { cmd: ID.to_owned(), msg: "`open` must be true or false".to_owned() }),
        };
        let url = self.feedback_address();
        if !open {
            return Ok(json!({ "url": url, "opened": false }));
        }
        let refused = if self.automated() && !self.automation_open_links {
            Some("only a person's click opens an address, unless DiaCraft was started with --automation-open-links".to_owned())
        } else if self.ui.insert.open_url.is_some() {
            Some("another address is still being opened: try again when it has opened".to_owned())
        } else {
            self.can_open_address(&url).err()
        };
        match refused {
            None => {
                self.ui.insert.open_url = Some(url.clone());
                Ok(json!({ "url": url, "opened": true }))
            }
            Some(why) => {
                // Said to whoever watched a click that opened nothing: a program's own call has the answer instead.
                if self.synthetic_frame || !self.automated() {
                    self.ui.help.said = Some(format!("The address was not opened: {why}."));
                }
                Ok(json!({ "url": url, "opened": false, "note": why }))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_body_names_the_program_and_gives_the_person_a_heading() {
        let text = body("1.2.3", "v1.2.3-4-gabc", "Linux", "English");
        assert_eq!(text, "DiaCraft 1.2.3 (v1.2.3-4-gabc), Linux, English\n\n### What happened, or what you would like\n\n");
    }

    #[test]
    fn the_system_is_said_as_a_person_says_it() {
        assert_eq!(system(OperatingSystem::Mac, false), "macOS");
        assert_eq!(system(OperatingSystem::Windows, false), "Windows");
        assert_eq!(system(OperatingSystem::Nix, false), "Linux");
        assert_eq!(system(OperatingSystem::Android, false), "another system");
        assert_eq!(system(OperatingSystem::Nix, true), "web browser on Linux");
    }

    /// The address is at most 1,500 bytes of body, cut where no character and no escape is split, however long the language's name is.
    #[test]
    fn a_long_language_name_is_cut_between_characters() {
        for name in ["é".repeat(3_000), "€".repeat(3_000), format!("{}é€", "a".repeat(3_000))] {
            let url = diacraft_help::url::feedback_url(&body("0.2.3", "abc", "Linux", &name));
            let encoded = url.split_once("?body=").unwrap().1;
            assert!(encoded.len() <= 1_500, "{} bytes", encoded.len());
            let read = diacraft_help::url::feedback_body_of(&url).expect("no escape and no character is split");
            assert!(read.starts_with("DiaCraft 0.2.3 (abc), Linux, "), "{read}");
        }
    }
}
