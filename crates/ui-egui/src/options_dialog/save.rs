//! The Save page of the Options dialog: AutoRecover's row, "Save AutoRecover information every [n] minutes".
//!
//! **A check box and a box of minutes from 1 to 120, ticked and 10 at first.** The spec gives the row as a check box and a number box with the range 0 to 120, 0 meaning no copies;
//! the page here has the check box mean "copies on", so the box holds 1 to 120 and a clear check box is the 0. OK sends one `window.recoveryInterval {minutes}` when the choice
//! changed: the box's number with the check box ticked, 0 with it clear. A clear check box greys the box and does not read it; ticking it again shows the number the box last held, or
//! ten when the copies were off at the start. A box that holds no whole number from 1 to 120 is refused in words under the row, and the dialog stays open on this page. **Ours:** the
//! page's group name, the row's words after the spec's, and the box's refusal; the page holds this row alone, and the spec's other Save rows (the file format, the last autosaved
//! version, the file locations) are not built.

use egui::{RichText, Ui};

use super::{OptionsDialog, OptionsTab, check_row_width};
use crate::app::DiacraftApp;
use crate::prefs_host::{DEFAULT_RECOVERY_MINUTES, MOST_RECOVERY_MINUTES};
use crate::theme::{self, Tokens, size};
use crate::widgets::text_width;

/// The words of the check box, which the box of minutes and the word "minutes" follow in the row.
const CAPTION: &str = "Save AutoRecover information every";

/// The longest text the box of minutes takes, in characters.
const MINUTES_CHARS: usize = 8;

/// What OK does with the Save page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Choice {
    /// The choice is what the window has: nothing is sent.
    Same,
    /// The minutes to send, 0 for none.
    Set(u16),
    /// The box holds no number in the range: the words are under it and the dialog stays open.
    Refused,
}

/// What the row shows, and what the window had when the dialog opened.
pub(super) struct RecoveryDraft {
    /// The minutes between copies the window had when the dialog opened, 0 for none.
    start: u16,
    /// What the check box shows.
    on: bool,
    /// What the box of minutes holds, as typed.
    minutes: String,
    /// Why OK was refused: the box holds no whole number from 1 to 120. Said under the row.
    pub(super) error: Option<String>,
}

impl RecoveryDraft {
    /// The row for a window whose copies come every `start` minutes (0: none).
    pub(super) fn of(start: u16) -> RecoveryDraft {
        let shown = if start > 0 { start } else { DEFAULT_RECOVERY_MINUTES };
        RecoveryDraft { start, on: start > 0, minutes: shown.to_string(), error: None }
    }

    /// The check box and the box as they show now. For tests and agents.
    pub(super) fn shown(&self) -> (bool, String) {
        (self.on, self.minutes.clone())
    }

    /// What OK would do: a clear box is the 0 and its minutes are not read.
    fn choice(&self) -> Result<Choice, String> {
        let minutes = if self.on { parse_minutes(&self.minutes)? } else { 0 };
        Ok(if minutes == self.start { Choice::Same } else { Choice::Set(minutes) })
    }
}

/// The number the box holds: a whole number of digits from 1 to 120, else the words that say what the box takes.
fn parse_minutes(text: &str) -> Result<u16, String> {
    minutes_of(text).ok_or_else(|| format!("Type a whole number from 1 to {MOST_RECOVERY_MINUTES}."))
}

/// The minutes `text` gives: digits from 1 to 120 with blanks around them, else none.
fn minutes_of(text: &str) -> Option<u16> {
    let typed = text.trim();
    if typed.is_empty() || !typed.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    typed.parse::<u16>().ok().filter(|minutes| (1..=MOST_RECOVERY_MINUTES).contains(minutes))
}

impl DiacraftApp {
    /// What OK does with the Save page. A refusal is kept in the dialog with the words, and the page opens.
    pub(super) fn recovery_choice(&mut self) -> Choice {
        let Some(dialog) = self.ui.options_dialog.as_mut() else { return Choice::Same };
        match dialog.recovery.choice() {
            Ok(choice) => choice,
            Err(words) => {
                dialog.recovery.error = Some(words);
                dialog.tab = OptionsTab::Save;
                Choice::Refused
            }
        }
    }

    /// Sends what OK chose of the Save page: one `window.recoveryInterval` when it changed.
    pub(super) fn send_recovery_choice(&mut self, choice: Choice) {
        if let Choice::Set(minutes) = choice
            && let Err(error) = self.execute("window.recoveryInterval", &serde_json::json!({"minutes": minutes}))
        {
            self.set_notice(&error.to_string());
        }
    }
}

/// The page of Save: the group Recovery copies, with AutoRecover's row.
pub(super) fn save_page(ui: &mut Ui, t: &Tokens, dialog: &mut OptionsDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.label(RichText::new("Save").font(theme::font(size::TAB)).color(t.text));
    ui.add_space(4.0);
    ui.label(RichText::new("Recovery copies").font(theme::font(size::LABEL)).color(t.text_dim));
    ui.spacing_mut().item_spacing.y = 2.0;
    recovery_row(ui, t, &mut dialog.recovery, seen);
    if let Some(error) = &dialog.recovery.error {
        let said = ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        seen.push(("options.recoveryMinutes.error".to_owned(), said.rect, true));
    }
    ui.add_space(8.0);
    let words = "With the box ticked, DiaCraft writes a copy of a drawing with unsaved changes every number of minutes you give, from 1 to 120, in a folder of its own: never into the drawing's file, and a drawing you have not changed gets none. After an unexpected close, the next start lists the copies, and File, Recover Drawings lists them again. Save, Save As and closing the drawing on purpose remove its copy. Clear the box to write none. It is kept with your settings. The browser writes no copies. The rest of this page is not built yet.";
    let said = ui.add(egui::Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
    seen.push(("options.note".to_owned(), said.rect, true));
}

/// The row "Save AutoRecover information every [n] minutes": the check box, the box of minutes (greyed while the check box is clear) and the word minutes.
fn recovery_row(ui: &mut Ui, t: &Tokens, draft: &mut RecoveryDraft, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let width = 26.0 + text_width(ui, CAPTION, &theme::font(size::LABEL));
        if check_row_width(ui, t, CAPTION, draft.on, true, "options.recovery".to_owned(), "", seen, width) {
            draft.on = !draft.on;
            draft.error = None;
        }
        let on = draft.on;
        let edit = ui.add_enabled(
            on,
            egui::TextEdit::singleline(&mut draft.minutes).desired_width(40.0).char_limit(MINUTES_CHARS).font(theme::font(size::LABEL)),
        );
        edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, on, "Minutes between AutoRecover copies"));
        seen.push(("options.recoveryMinutes".to_owned(), edit.rect, on));
        if edit.changed() {
            draft.error = None;
        }
        ui.label(RichText::new("minutes").font(theme::font(size::LABEL)).color(if on { t.text } else { t.text_disabled }));
    });
}

#[cfg(kani)]
mod kani_proofs;
