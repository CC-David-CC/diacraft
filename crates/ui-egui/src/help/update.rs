//! The notice after an update: the first start of a version newer than the one the person's settings last
//! recorded says so once in the status bar, with a link to the topic What's New. Nothing opens by itself.
//!
//! The version recorded is `interface.last_seen_version` of the settings. **Settings that exist and record no version are an update from an older DiaCraft** (the owner's
//! ruling): the older one recorded none. So is a recorded value that is no version, which the settings drop. A first start, where no settings existed, records
//! its version and says nothing; in a browser's storage that record is the run's own and is written with the first setting the person changes, so that opening writes nothing and
//! the next visit is no update. An older build says nothing and leaves the newer version recorded, so that going back and forth does not say it again.

use crate::app::DiacraftApp;

/// The longest text that is read as a version, in bytes.
const MAX_VERSION_BYTES: usize = 32;

/// The three numbers of a version (`0.2.7`, and `0.2.7-rc.1` or `0.2.7+build`, whose parts after `-` or `+` are not compared), or `None` for what is no version.
pub(crate) fn version_of(text: &str) -> Option<(u32, u32, u32)> {
    if text.len() > MAX_VERSION_BYTES || !text.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'+')) {
        return None;
    }
    let core = text.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let mut number = || {
        let part = parts.next()?;
        if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) { None } else { part.parse::<u32>().ok() }
    };
    let version = (number()?, number()?, number()?);
    parts.next().is_none().then_some(version)
}

/// What a start writes of the version it runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Record {
    /// Nothing: a build that is not newer leaves what the settings record.
    Nothing,
    /// The version, kept for the first change that is the person's: a first start.
    Unsaved,
    /// The version, written now: a start that says an update.
    Saved,
}

/// What a start does about an update (see the module), from the version the settings record (`None` for none, or none that reads), the version of the build (`None` if it
/// does not read) and whether the settings were stored before this start: whether it says an update, and what it records. A notice already up is the caller's to weigh.
pub(crate) fn start_step(recorded: Option<(u32, u32, u32)>, running: Option<(u32, u32, u32)>, stored: bool) -> (bool, Record) {
    let update = match (recorded, running) {
        (Some(recorded), Some(running)) => running > recorded,
        (Some(_), None) => false,
        (None, _) => stored,
    };
    let record = if update {
        Record::Saved
    } else if recorded.is_some() {
        Record::Nothing
    } else {
        Record::Unsaved
    };
    (update, record)
}

impl DiacraftApp {
    /// Says once that DiaCraft was updated, when it was (see the module), and records the version of this build. **A program calls this last**, after its other
    /// notices: with one already up the update is not said and not recorded, so that the next start says it. A window with no settings says nothing.
    #[must_use]
    pub fn with_update_notice(mut self) -> DiacraftApp {
        let current = env!("CARGO_PKG_VERSION");
        let Some((recorded, stored)) = self.prefs.as_ref().map(|p| (version_of(&p.get().interface.last_seen_version), p.was_stored())) else {
            return self;
        };
        let (update, record) = start_step(recorded, version_of(current), stored);
        if record == Record::Nothing {
            return self;
        }
        if update {
            if self.notice.is_some() {
                return self;
            }
            self.set_notice(&format!("DiaCraft was updated to {current}. What's new"));
            self.ui.help.update_words = self.notice().map(str::to_owned);
        }
        if let Some(profile) = self.prefs.as_mut() {
            // Said, or a first start: a first start's record waits in a browser's storage for the first change that is the person's.
            let write = |p: &mut crate::prefs_host::WindowPrefs| p.interface.last_seen_version = current.to_owned();
            match record {
                Record::Saved => {
                    profile.update(write);
                }
                Record::Unsaved => {
                    profile.update_unsaved(write);
                }
                Record::Nothing => {}
            }
        }
        self
    }

    /// Whether `words`, a notice of the status bar, is the one of an update, whose link a click opens.
    pub(crate) fn is_update_notice(&self, words: &str) -> bool {
        self.ui.help.update_words.as_deref() == Some(words)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_version_is_three_numbers() {
        assert_eq!(version_of("0.2.7"), Some((0, 2, 7)));
        assert_eq!(version_of("10.0.1-rc.2"), Some((10, 0, 1)));
        assert_eq!(version_of("1.2.3+build5"), Some((1, 2, 3)));
        for text in ["", "1", "1.2", "1.2.3.4", "a.b.c", "1.2.x", "-1.0.0", "+1.0.0", "1..3", " 1.2.3", "1.2.3 ", "99999999999.0.0"] {
            assert_eq!(version_of(text), None, "{text:?}");
        }
        assert_eq!(version_of(&"1".repeat(1_000)), None);
        assert!(version_of(env!("CARGO_PKG_VERSION")).is_some(), "the build's own version reads");
        assert!(version_of("0.2.10") > version_of("0.2.9"), "numbers compare as numbers");
    }

    /// The rule as `with_update_notice` held it inline before [`start_step`] was taken out of it: whether a start says an update, and whether it records
    /// nothing (`None`), keeps its version unsaved (`Some(false)`) or writes it (`Some(true)`).
    fn inline_rule(recorded: Option<(u32, u32, u32)>, running: Option<(u32, u32, u32)>, stored: bool) -> (bool, Option<bool>) {
        let update = match (recorded, running) {
            (Some(recorded), Some(running)) => running > recorded,
            (Some(_), None) => false,
            (None, _) => stored,
        };
        if recorded.is_some() && !update {
            return (false, None);
        }
        (update, Some(update))
    }

    #[test]
    fn the_step_of_a_start_is_the_rule_it_was_taken_out_of() {
        let versions = [None, Some((0, 2, 6)), Some((0, 2, 7)), Some((0, 2, 8)), Some((0, 3, 0)), Some((1, 0, 0))];
        for recorded in versions {
            for running in versions {
                for stored in [false, true] {
                    let (says, record) = start_step(recorded, running, stored);
                    let written = match record {
                        Record::Nothing => None,
                        Record::Unsaved => Some(false),
                        Record::Saved => Some(true),
                    };
                    assert_eq!((says, written), inline_rule(recorded, running, stored), "{recorded:?} {running:?} {stored}");
                }
            }
        }
    }
}
