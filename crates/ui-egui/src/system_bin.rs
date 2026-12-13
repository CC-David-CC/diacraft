//! The system's bin, as a host gives it to the window: what **Delete file** on a recent drawing's row
//! does. The owner chose it on 2026-11-29 as "Standard set + Delete file", described as "Also delete the file itself, with a confirmation, moving it to the system bin.",
//! and ruled on 2026-12-03 for a bin that cannot take the file: "Warn, then allow permanent delete".
//!
//! * **The bin is the host's** ([`SystemBin`]), as the system clipboard is: the desktop app gives the window its platform's bin (`apps/diacraft/src/system_bin.rs`: the
//!   Recycle Bin on Windows, the Trash on macOS and on Linux). **A window that was given none has no bin**, and Delete file refuses in words: a test that forgets to give
//!   its own bin can never reach the person's, and the browser, which keeps no list of recent drawings, has none.
//! * **It asks first** ([`DiacraftApp::ask_to_bin`]): "Move plan.vsdx to the Trash?", with the folder the file is in under it, **Move to Trash** and **Cancel**. Cancel has the
//!   keyboard when the card appears, so Enter does not move the file, and Escape is Cancel.
//! * **A bin that cannot take the file is asked about again.** When the host can tell so before it moves anything ([`SystemBin::cannot_take`]), a second question names the
//!   file, its folder and why, says that the file will be deleted permanently, and has **Delete permanently** and **Cancel**, Cancel by default. Only its yes deletes
//!   ([`SystemBin::delete_permanently`]).
//! * **A host that does not trust its bin keeps a safety copy** (the owner's ruling of 2026-12-03, Windows). The status bar says where the copy is as soon as it is made.
//!   When the bin then does not show the file ([`Taken::NotShown`]), the window says so, names the place of the copy and asks whether to delete it: **Delete copy** and
//!   **Keep copy**, Keep copy by default. Copies left over are told in one line when the window is given the bin ([`SystemBin::kept_copies`]).
//! * **Only a person says yes to a permanent delete.** A press of Delete permanently or Delete copy that the control channel's input made deletes nothing and says so;
//!   and once such input has reached one of those questions, its yes takes a press of the pointer on the button, not of a key, and the keyboard is given back to the
//!   other button, so that a program cannot aim the person's Enter at the delete. There is no command for Delete file.
//! * **The window checks before it asks and again before it moves or deletes**, and refuses in words ("plan.vsdx was not deleted: ..."), doing nothing: the file is not there
//!   any more, a folder or something else that is not a file is at its name, the window holds that file now (it is not deleted under the drawing), another file is on its
//!   way to the bin, or there is no bin. A move or a delete that fails is the host's refusal, in its words, and never leads to the second question.
//! * **The work runs on a thread of its own** ([`DiacraftApp::run_in_background`]): a bin on a network share may take its time, and the window is never held. Its answer is
//!   taken before a frame ([`DiacraftApp::advance_bin`]), and the thread asks for that frame when it answers, so the words come with no input from the person.
//! * **A move that does not answer is told**. Measured on Windows (2026-12-04): a drawing larger than the Recycle Bin may hold stayed where it was, with its
//!   safety copy and no words, because the system's call waited on a question of its own that the person did not see (`apps/diacraft/src/system_bin.rs` says why). So
//!   the safety copy's line is said on the page of the list too, which covers the status bar while the File view is open, and once a move has gone
//!   [`UNANSWERED_AFTER`] of the window's time (`clock.rs`) with no answer, the page and the status bar say that the bin has not answered, that the system
//!   ([`platform_system_name`]) may be asking whether to delete the file permanently, in a question that may be behind this window, and that a safety copy is kept
//!   whatever the answer. The move goes on, and its answer, when it comes, ends it as ever (the copy removed or kept); nothing here answers or cancels the system's
//!   question.
//! * There is no undo step: the bin is how a person takes the file back.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Duration;

use diacraft_engine::shown;
use egui::{Context, Id, Key, Modifiers, vec2};

use crate::app::DiacraftApp;
use crate::theme::{self, Tokens, size};

/// The system's bin: where a file goes when a person deletes it, and whence they can take it back.
pub trait SystemBin: Send + Sync {
    /// The platform's name for its bin, as the question and the words about it say it ("Move plan.vsdx to the {name}?"): `Recycle Bin` on Windows, `Trash` on macOS and
    /// on Linux.
    fn name(&self) -> &str;

    /// Moves the file at `path` into the bin. **It never deletes the file itself**: when it cannot move it, the file is left where it is, and the answer is why, in words
    /// that follow "plan.vsdx was not deleted: " (no full stop at the end). A host that does not trust its bin keeps a copy of the file first, and calls `copied` with
    /// where the copy is **before** it moves anything; with no copy it moves nothing. It may take its time: the window calls it on a thread of its own.
    fn take(&self, path: &Path, copied: &dyn Fn(&Path)) -> Result<Taken, String>;

    /// Deletes a copy the host kept ([`Taken::NotShown`]), for good: the person has said yes. A host deletes nothing but its own copies, and answers why not in words
    /// that follow "The copy of plan.vsdx was not deleted: " (no full stop at the end).
    fn delete_copy(&self, _copy: &Path) -> Result<(), String> {
        Err("no copy is kept here".to_owned())
    }

    /// The copies the host still keeps: how many, and the folder that holds them; `None` when it keeps none. The window says so once, when it is given the bin.
    fn kept_copies(&self) -> Option<(usize, PathBuf)> {
        None
    }

    /// Why the bin cannot take the file at `path`, when the host can tell **before it moves anything**, as words that follow "It cannot be moved because " (no full stop);
    /// `None` when the bin takes it, or the host cannot tell. The window then asks a second question, and only its yes calls [`SystemBin::delete_permanently`]. It may take
    /// its time: the window calls it on a thread of its own, just before [`SystemBin::take`].
    fn cannot_take(&self, _path: &Path) -> Option<String> {
        None
    }

    /// Deletes the file at `path` permanently: the person has said yes to the second question. A host deletes only where [`SystemBin::cannot_take`] would still say that the
    /// bin cannot take it, and answers why not in the words of [`SystemBin::take`]. A host with no check of its own never deletes.
    fn delete_permanently(&self, _path: &Path) -> Result<(), String> {
        Err("it can only be moved to the bin here, not deleted permanently".to_owned())
    }
}

/// What a move to the bin did.
#[derive(Debug, PartialEq, Eq)]
pub enum Taken {
    /// The file is in the bin, as far as the host can tell, and the host keeps no copy of it.
    InBin,
    /// The file left its folder and the bin does not show it; a copy of it is kept at `copy`.
    NotShown { copy: PathBuf },
}

/// The platform's name for the bin of the system the window was built for: what the words say when the host gave the window no bin.
pub fn platform_bin_name() -> &'static str {
    if cfg!(target_os = "windows") { "Recycle Bin" } else { "Trash" }
}

/// The platform's own name, as the words about a bin that has not answered begin a sentence with it: `Windows`, `macOS`, or `The system` elsewhere.
pub fn platform_system_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "Windows"
    } else if cfg!(target_os = "macos") {
        "macOS"
    } else {
        "The system"
    }
}

/// The longest a name or a folder is shown in the question and the words about the bin, in characters: a path can be any length, and a card is no place for all of it.
const SHOWN_NAME: usize = 64;
const SHOWN_FOLDER: usize = 160;
/// The longest the place of a safety copy is shown: the person has to find it, so it is given room.
const SHOWN_PLACE: usize = 300;

/// How long a move to the bin may go with no answer before the window says so, in the window's time (`clock.rs`).
pub const UNANSWERED_AFTER: Duration = Duration::from_secs(1);

/// What the window keeps of the system's bin.
#[derive(Default)]
pub(crate) struct Binning {
    host: Option<Arc<dyn SystemBin>>,
    /// The file the question is about, while it is on the screen.
    asking: Option<PathBuf>,
    /// The second question, while it is on the screen: the bin cannot take the file, so delete it permanently?
    warning: Option<Warning>,
    /// The question about a copy, while it is on the screen: the bin does not show the file, so delete the copy too?
    copy: Option<CopyAsking>,
    /// Cancel takes the keyboard in the first frame of a question.
    fresh: bool,
    /// A file on its way to the bin, and the answer of the thread that moves it.
    moving: Option<Moving>,
    /// What the last move to the bin, or the last refusal, said, until the next one: the page the person deleted from shows it.
    said: Option<Outcome>,
}

/// A file the bin cannot take, and why.
struct Warning {
    path: PathBuf,
    why: String,
    /// Whether input a program handed the window has reached the question while it was on the screen.
    program_used: bool,
}

/// A copy of a file the bin does not show.
struct CopyAsking {
    /// Where the file was.
    path: PathBuf,
    copy: PathBuf,
    program_used: bool,
}

/// A file on its way to the bin, or being deleted.
struct Moving {
    path: PathBuf,
    rx: Receiver<Answer>,
    /// When the work began, by the window's clock.
    since: Duration,
    /// Whether it is a move to the bin, which is told when it does not answer.
    watched: bool,
    /// Whether that was told.
    told: bool,
    /// Where the safety copy is, once the host has said.
    copy: Option<PathBuf>,
}

/// What the thread that moves or deletes a file answers.
enum Answer {
    /// A safety copy is made, at this place; the move follows.
    Copied(PathBuf),
    /// It is in the bin.
    Moved,
    /// It left its folder and the bin does not show it; the copy is at this place.
    NotShown(PathBuf),
    /// The copy was deleted.
    CopyDeleted,
    /// The copy at this place was not deleted, and why.
    CopyNotDeleted(PathBuf, String),
    /// Nothing was done: the bin cannot take it, and why.
    CannotTake(String),
    /// It was deleted permanently.
    Deleted,
    /// Nothing was done, and why.
    Failed(String),
}

/// How a Delete file ended, in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The file is in the bin: "plan.vsdx was moved to the Trash."
    Moved(String),
    /// Nothing was moved: "plan.vsdx was not deleted: {reason}."
    Refused(String),
    /// The file was deleted permanently: "plan.vsdx in {folder} was permanently deleted."
    Deleted(String),
    /// The file left its folder, the bin does not show it, and a copy of it is kept.
    Kept(String),
    /// The move has not ended: what can be said of it so far (where its safety copy is, and that the bin has not answered yet).
    Working(String),
}

impl Outcome {
    /// The words.
    pub fn words(&self) -> &str {
        match self {
            Outcome::Moved(words) | Outcome::Refused(words) | Outcome::Deleted(words) | Outcome::Kept(words) | Outcome::Working(words) => words,
        }
    }
}

/// The file's name as the words show it.
fn name_of(path: &Path) -> String {
    path.file_name().map_or_else(|| shown(&path.to_string_lossy(), SHOWN_NAME), |name| shown(&name.to_string_lossy(), SHOWN_NAME))
}

/// Where a copy is, as the words show it.
fn place_of(copy: &Path) -> String {
    shown(&copy.to_string_lossy(), SHOWN_PLACE)
}

/// The folder the file is in, as the words show it.
fn folder_of(path: &Path) -> String {
    path.parent().map_or_else(String::new, |folder| shown(&folder.to_string_lossy(), SHOWN_FOLDER))
}

/// Whether `a` and `b` name one file as the list compares paths: as text, ignoring case on Windows and macOS, whose file systems ignore it, and minding it
/// elsewhere. No link is followed.
pub(crate) fn same_path(a: &Path, b: &Path) -> bool {
    if cfg!(any(target_os = "windows", target_os = "macos")) {
        a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase()
    } else {
        a == b
    }
}

/// Why the file at `path` cannot go to the bin, as words that follow "was not deleted: ", or `None` when it can: it must be there, and be a file (or a link, which is
/// what moves; what it leads to stays). A folder is never moved: a recent drawing's row is a file, and a folder that took its name is not what the person chose.
pub fn not_movable(path: &Path) -> Option<String> {
    match std::fs::symlink_metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(format!("it is no longer in {}", folder_of(path))),
        Err(e) => Some(format!("it could not be reached ({})", shown(&e.to_string(), SHOWN_FOLDER))),
        Ok(meta) if meta.is_dir() => Some("a folder has that name now, and a folder is not moved".to_owned()),
        Ok(meta) if meta.is_file() || meta.file_type().is_symlink() => None,
        Ok(_) => Some("what has that name now is not a file".to_owned()),
    }
}

impl DiacraftApp {
    /// Gives the window the system's bin ([`SystemBin`]). With none, Delete file refuses in words. Safety copies left over are told in one line of the status bar, after
    /// what the start already says.
    pub fn with_system_bin(mut self, bin: Arc<dyn SystemBin>) -> DiacraftApp {
        if let Some((count, folder)) = bin.kept_copies() {
            let place = place_of(&folder);
            let line = if count == 1 {
                format!("1 safety copy of a deleted drawing is in {place}.")
            } else {
                format!("{count} safety copies of deleted drawings are in {place}.")
            };
            let said = self.notice().map_or_else(|| line.clone(), |said| format!("{said}; {line}"));
            self.set_notice(&said);
        }
        self.binning.host = Some(bin);
        self
    }

    /// Whether the window was given a bin.
    pub fn has_system_bin(&self) -> bool {
        self.binning.host.is_some()
    }

    /// The name of the bin the words say: the host's, or the platform's when there is no host.
    pub fn bin_name(&self) -> String {
        self.binning.host.as_ref().map_or_else(|| platform_bin_name().to_owned(), |host| host.name().to_owned())
    }

    /// Whether the question "Move plan.vsdx to the Trash?" is on the screen.
    pub fn bin_question_open(&self) -> bool {
        self.binning.asking.is_some()
    }

    /// The file the question is about, while it is on the screen.
    pub fn bin_question_file(&self) -> Option<&Path> {
        self.binning.asking.as_deref()
    }

    /// Whether the second question, "delete it permanently?", is on the screen.
    pub fn bin_warning_open(&self) -> bool {
        self.binning.warning.is_some()
    }

    /// The file the second question is about, while it is on the screen.
    pub fn bin_warning_file(&self) -> Option<&Path> {
        self.binning.warning.as_ref().map(|warning| warning.path.as_path())
    }

    /// Whether the question about a copy, "delete it permanently?", is on the screen.
    pub fn bin_copy_question_open(&self) -> bool {
        self.binning.copy.is_some()
    }

    /// Whether a file is on its way to the bin.
    pub fn binning_now(&self) -> bool {
        self.binning.moving.is_some()
    }

    /// What the last Delete file said, until the next one.
    pub fn bin_outcome(&self) -> Option<&Outcome> {
        self.binning.said.as_ref()
    }

    /// Lets go of what the last Delete file said (the page that showed it was left, or its message dismissed).
    pub(crate) fn forget_bin_outcome(&mut self) {
        self.binning.said = None;
    }

    /// Why `path` cannot go to the bin now, as words that follow "was not deleted: ", or `None` when it can.
    fn bin_refusal(&self, path: &Path) -> Option<String> {
        if self.binning.host.is_none() {
            return Some(format!("there is no {} to move it to", self.bin_name()));
        }
        if self.binning.moving.is_some() {
            return Some(format!("another file is on its way to the {}; try again when it is there", self.bin_name()));
        }
        // The drawing the window holds is not deleted under it (ours).
        if self.session.path().is_some_and(|own| same_path(own, path)) {
            return Some("it is the drawing open in this window".to_owned());
        }
        not_movable(path)
    }

    /// Refuses to move `path` to the bin, in words, and moves nothing.
    fn refuse_to_bin(&mut self, path: &Path, reason: &str) {
        let words = format!("{} was not deleted: {reason}.", name_of(path));
        self.set_notice(&words);
        self.binning.said = Some(Outcome::Refused(words));
    }

    /// Delete file: asks whether to move the file at `path` to the bin, or refuses in words when it cannot go there. → whether the question is on the screen.
    pub fn ask_to_bin(&mut self, path: &Path) -> bool {
        if let Some(reason) = self.bin_refusal(path) {
            self.refuse_to_bin(path, &reason);
            return false;
        }
        self.binning.said = None;
        // A later question left standing is dropped, which deletes nothing.
        self.binning.warning = None;
        self.binning.copy = None;
        self.binning.asking = Some(path.to_path_buf());
        self.binning.fresh = true;
        true
    }

    /// Moves the file at `path` to the bin, once the person (or a program driving the window) has answered the question, on a thread of its own: the answer comes before a
    /// later frame. The window checks again first: what was there when the question was asked may not be now. A bin that says it cannot take the file is not asked to, and
    /// the second question follows. → whether the work started; when it did not, what was said is the refusal.
    pub(crate) fn move_to_bin(&mut self, ctx: &Context, path: &Path) -> bool {
        self.check_and_work(ctx, path, true, |host, target, say| match host.cannot_take(target) {
            Some(why) => Answer::CannotTake(why),
            None => match host.take(target, &|copy| say(Answer::Copied(copy.to_path_buf()))) {
                Ok(Taken::InBin) => Answer::Moved,
                Ok(Taken::NotShown { copy }) => Answer::NotShown(copy),
                Err(reason) => Answer::Failed(reason),
            },
        })
    }

    /// Deletes the file at `path` permanently, on a thread of its own: **only for the person's yes to the second question** (`bin_warning`). The window checks again first,
    /// and the host checks again whether the bin really cannot take it.
    fn delete_for_good(&mut self, ctx: &Context, path: &Path) -> bool {
        self.check_and_work(ctx, path, false, |host, target, _| host.delete_permanently(target).map_or_else(Answer::Failed, |()| Answer::Deleted))
    }

    /// Deletes the copy of the file that was at `path`, on a thread of its own: **only for the person's yes** (`bin_copy_question`). The file is gone, so nothing is
    /// asked of its path.
    fn delete_the_copy(&mut self, ctx: &Context, path: &Path, copy: PathBuf) {
        let reason = match (&self.binning.host, &self.binning.moving) {
            (None, _) => "there is no bin".to_owned(),
            (_, Some(_)) => format!("another file is on its way to the {}", self.bin_name()),
            (Some(_), None) => {
                let kept = copy.clone();
                let started = self.work(ctx, path, false, move |host, _, _| match host.delete_copy(&copy) {
                    Ok(()) => Answer::CopyDeleted,
                    Err(reason) => Answer::CopyNotDeleted(copy, reason),
                });
                match started {
                    Ok(()) => return,
                    Err(reason) => return self.say_copy_stays(path, &kept, &reason),
                }
            }
        };
        self.say_copy_stays(path, &copy, &reason);
    }

    /// The copy of the file that was at `path` was not deleted, and why: it stays where it is.
    fn say_copy_stays(&mut self, path: &Path, copy: &Path, reason: &str) {
        let reason = shown(reason.trim_end_matches('.'), SHOWN_FOLDER);
        let words = format!("The copy of {} was not deleted: {reason}. It is in {}.", name_of(path), place_of(copy));
        self.set_notice(&words);
        self.binning.said = Some(Outcome::Refused(words));
    }

    /// Runs `work` with the host's bin for the file at `path`, after the window's own checks; `watched` for a move, which is told when it does not answer.
    fn check_and_work(
        &mut self,
        ctx: &Context,
        path: &Path,
        watched: bool,
        work: impl FnOnce(&dyn SystemBin, &Path, &dyn Fn(Answer)) -> Answer + Send + 'static,
    ) -> bool {
        if let Some(reason) = self.bin_refusal(path) {
            self.refuse_to_bin(path, &reason);
            return false;
        }
        match self.work(ctx, path, watched, work) {
            Ok(()) => true,
            Err(reason) => {
                self.refuse_to_bin(path, &reason);
                false
            }
        }
    }

    /// Runs `work` with the host's bin on a thread of its own: what it says on the way, and what it answers at its end, come before later frames, which the thread asks
    /// for. `watched`: a move, which is told when it does not answer ([`UNANSWERED_AFTER`]).
    fn work(
        &mut self,
        ctx: &Context,
        path: &Path,
        watched: bool,
        work: impl FnOnce(&dyn SystemBin, &Path, &dyn Fn(Answer)) -> Answer + Send + 'static,
    ) -> Result<(), String> {
        let Some(host) = self.binning.host.clone() else { return Err(format!("there is no {} to move it to", self.bin_name())) };
        let (tx, rx) = channel();
        let target = path.to_path_buf();
        let wake = ctx.clone();
        self.run_in_background("diacraft-bin", move || {
            let say = |answer: Answer| {
                // The window may have closed and dropped its end: nothing is left to tell.
                let _ = tx.send(answer);
                wake.request_repaint();
            };
            let last = work(host.as_ref(), &target, &say);
            say(last);
        })
        .map_err(|e| format!("the work could not be started ({})", shown(&e.to_string(), SHOWN_FOLDER)))?;
        self.binning.said = None;
        self.binning.moving = Some(Moving { path: path.to_path_buf(), rx, since: self.clock.now(), watched, told: false, copy: None });
        ctx.request_repaint();
        Ok(())
    }

    /// Takes what the thread that moves or deletes a file has said, once it has. Runs before every frame.
    pub(crate) fn advance_bin(&mut self, ctx: &Context) {
        let Some(mut moving) = self.binning.moving.take() else { return };
        loop {
            match moving.rx.try_recv() {
                // Not the end: the move follows. The page of the list says it too, since the File view covers the status bar, unless the warning below
                // holds the place.
                Ok(Answer::Copied(copy)) => {
                    // Once the warning that the bin has not answered is shown, the copy's line must not take its place: it is the warning that says the
                    // system may be asking a question behind this window (CodeRabbit p2-13 #4).
                    if !moving.told {
                        let words = format!("A safety copy of {} is in {}.", name_of(&moving.path), place_of(&copy));
                        self.set_notice(&words);
                        self.binning.said = Some(Outcome::Working(words));
                    }
                    moving.copy = Some(copy);
                }
                Ok(answer) => return self.bin_answered(ctx, &moving.path, answer),
                Err(TryRecvError::Empty) => {
                    self.tell_unanswered(&mut moving);
                    self.binning.moving = Some(moving);
                    // The thread asks for a frame when it answers; this one looks at the clock again.
                    ctx.request_repaint_after(Duration::from_millis(100));
                    return;
                }
                Err(TryRecvError::Disconnected) => {
                    let answer = Answer::Failed(format!("the {} gave no answer", self.bin_name()));
                    return self.bin_answered(ctx, &moving.path, answer);
                }
            }
        }
    }

    /// Says, once, that a move has gone [`UNANSWERED_AFTER`] with no answer: the system's call may be waiting on a question of its own, in a window the person does not
    /// see, and the person is told where the safety copy is.
    fn tell_unanswered(&mut self, moving: &mut Moving) {
        if !moving.watched || moving.told || self.clock.now().saturating_sub(moving.since) < UNANSWERED_AFTER {
            return;
        }
        moving.told = true;
        let name = name_of(&moving.path);
        let bin = self.bin_name();
        let system = platform_system_name();
        let asked = format!(
            "The {bin} has not answered about {name} yet. {system} may be asking whether to delete it permanently, in a question that may be behind this window."
        );
        let words = match &moving.copy {
            Some(copy) => format!("{asked} A safety copy is kept in {}, whatever the answer.", place_of(copy)),
            None => asked,
        };
        self.set_notice(&words);
        self.binning.said = Some(Outcome::Working(words));
    }

    /// What the work on the file at `path` ended with.
    fn bin_answered(&mut self, ctx: &Context, path: &Path, answer: Answer) {
        match answer {
            Answer::Copied(_) => {}
            Answer::Moved => {
                let words = format!("{} was moved to the {}.", name_of(path), self.bin_name());
                self.set_notice(&words);
                self.binning.said = Some(Outcome::Moved(words));
                self.binned(path);
            }
            Answer::NotShown(copy) => {
                // The row goes first: what it says of a list that cannot be written must not take the place of where the copy is.
                self.binned(path);
                let words = format!("The {} did not take {}. A copy is kept in {}.", self.bin_name(), name_of(path), place_of(&copy));
                self.set_notice(&words);
                self.binning.said = Some(Outcome::Kept(words));
                self.binning.copy = Some(CopyAsking { path: path.to_path_buf(), copy, program_used: false });
                self.binning.fresh = true;
            }
            Answer::CannotTake(why) => {
                let why = shown(why.trim_end_matches('.'), SHOWN_FOLDER + SHOWN_NAME);
                self.binning.warning = Some(Warning { path: path.to_path_buf(), why, program_used: false });
                self.binning.fresh = true;
            }
            Answer::Deleted => {
                let words = format!("{} in {} was permanently deleted.", name_of(path), folder_of(path));
                self.set_notice(&words);
                self.binning.said = Some(Outcome::Deleted(words));
                self.binned(path);
            }
            Answer::CopyDeleted => {
                let words = format!("The copy of {} was permanently deleted.", name_of(path));
                self.set_notice(&words);
                self.binning.said = Some(Outcome::Deleted(words));
            }
            Answer::CopyNotDeleted(copy, reason) => self.say_copy_stays(path, &copy, &reason),
            Answer::Failed(reason) => {
                let reason = shown(reason.trim_end_matches('.'), SHOWN_FOLDER + SHOWN_NAME);
                self.refuse_to_bin(path, &reason);
            }
        }
        ctx.request_repaint();
    }

    /// A file is in the bin, or deleted: what the window keeps of it goes (its recent row and its favourite).
    fn binned(&mut self, path: &Path) {
        self.forget_binned(path);
    }

    /// Delete file's question that is on the screen, if one is.
    pub(crate) fn bin_question(&mut self, ctx: &Context, t: Tokens) {
        if self.binning.asking.is_some() {
            self.bin_first_question(ctx, t);
        } else if self.binning.warning.is_some() {
            self.bin_warning(ctx, t);
        } else if self.binning.copy.is_some() {
            self.bin_copy_question(ctx, t);
        }
    }

    /// The question "Move plan.vsdx to the Trash?": Move to Trash moves the file, Cancel and Escape leave it.
    fn bin_first_question(&mut self, ctx: &Context, t: Tokens) {
        let Some(path) = self.binning.asking.clone() else { return };
        let bin = self.bin_name();
        let card = Card {
            id: "card_bin",
            heading: format!("Move {} to the {bin}?", name_of(&path)),
            details: vec![format!("It is in {}.", folder_of(&path))],
            yes: ("bin.move", format!("Move to {bin}")),
            no: ("bin.cancel", "Cancel"),
        };
        match self.bin_card(ctx, t, &card, false) {
            Some(true) => {
                self.binning.asking = None;
                self.move_to_bin(ctx, &path);
            }
            Some(false) => self.binning.asking = None,
            None => {}
        }
    }

    /// The second question, when the bin cannot take the file (owner ruling 2026-12-03): it says that the file will be deleted permanently, and only **Delete permanently**
    /// deletes it. **A program cannot say yes** (`bin_card`).
    fn bin_warning(&mut self, ctx: &Context, t: Tokens) {
        let program = !self.person_acts();
        let Some(warning) = self.binning.warning.as_mut() else { return };
        warning.program_used |= program;
        let (path, why, program_used) = (warning.path.clone(), warning.why.clone(), warning.program_used);
        let card = Card {
            id: "card_bin_permanent",
            heading: format!("{} cannot be moved to the {}. Delete it permanently?", name_of(&path), self.bin_name()),
            details: vec![
                format!("It is in {}.", folder_of(&path)),
                format!("It cannot be moved because {why}."),
                "It cannot be got back.".to_owned(),
            ],
            yes: ("bin.delete", "Delete permanently".to_owned()),
            no: ("bin.keep", "Cancel"),
        };
        match self.bin_card(ctx, t, &card, program_used) {
            Some(true) if program => self.refuse_to_bin(&path, "a program cannot say yes to deleting a file permanently"),
            Some(true) => {
                self.binning.warning = None;
                self.delete_for_good(ctx, &path);
            }
            Some(false) => self.binning.warning = None,
            None => {}
        }
    }

    /// The question after the fact, when the bin does not show the file: it names the place of the copy, and only **Delete copy** deletes it; **Keep copy** is the default.
    /// A program cannot say yes.
    fn bin_copy_question(&mut self, ctx: &Context, t: Tokens) {
        let program = !self.person_acts();
        let Some(asking) = self.binning.copy.as_mut() else { return };
        asking.program_used |= program;
        let (path, copy, program_used) = (asking.path.clone(), asking.copy.clone(), asking.program_used);
        let card = Card {
            id: "card_bin_copy",
            heading: format!("The {} did not take {}.", self.bin_name(), name_of(&path)),
            details: vec![format!("A copy is kept in {}.", place_of(&copy)), "Delete the copy permanently?".to_owned()],
            yes: ("bin.copy.delete", "Delete copy".to_owned()),
            no: ("bin.copy.keep", "Keep copy"),
        };
        match self.bin_card(ctx, t, &card, program_used) {
            Some(true) if program => self.say_copy_stays(&path, &copy, "a program cannot say yes to deleting a file permanently"),
            Some(true) => {
                self.binning.copy = None;
                self.delete_the_copy(ctx, &path, copy);
            }
            Some(false) => self.binning.copy = None,
            None => {}
        }
    }

    /// Draws a question of Delete file. → `Some(true)` for its yes, `Some(false)` for its no or Escape. The no button has the keyboard when the card first appears, so
    /// that Enter, pressed by habit, leaves things as they are.
    ///
    /// `program_used`: input a program handed the window has reached this question, so the keyboard may be where the program put it. The yes then takes a press of the
    /// pointer on the button and nothing of the keyboard, and in a program's frame the keyboard is given back to the no.
    fn bin_card(&mut self, ctx: &Context, t: Tokens, card: &Card, program_used: bool) -> Option<bool> {
        let screen = ctx.content_rect();
        let fresh = std::mem::take(&mut self.binning.fresh);
        let program = !self.person_acts();
        let (mut yes, mut no) = (false, false);
        let mut drawn: Vec<(&'static str, egui::Rect)> = Vec::new();
        let modal = egui::Modal::new(Id::unique(card.id)).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_max_width((screen.width() - 80.0).clamp(220.0, 420.0));
            let label = ui.add(egui::Label::new(egui::RichText::new(&card.heading).font(theme::font(size::TAB + 1.0)).color(t.text)).wrap());
            label.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &card.heading));
            for detail in &card.details {
                ui.add(egui::Label::new(egui::RichText::new(detail).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
            }
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                crate::widgets::dialog_help(ui, card.id, None);
                let button = ui.add(egui::Button::new(egui::RichText::new(&card.yes.1).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                yes = if program_used { button.clicked_by(egui::PointerButton::Primary) } else { button.clicked() };
                drawn.push((card.yes.0, button.rect));
                let other = ui.add(egui::Button::new(egui::RichText::new(card.no.1).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                if fresh || program {
                    other.request_focus();
                }
                no = other.clicked();
                drawn.push((card.no.0, other.rect));
            });
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect) in drawn {
            self.note(name, rect, true);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            no = true;
        }
        if no { Some(false) } else { yes.then_some(true) }
    }
}

/// A question of Delete file: its words, and its two buttons by element name and label.
struct Card {
    id: &'static str,
    heading: String,
    details: Vec<String>,
    yes: (&'static str, String),
    no: (&'static str, &'static str),
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]

    use super::*;

    fn scratch(what: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("diacraft-bin-unit-{what}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn only_a_file_or_a_link_that_is_there_is_movable() {
        let dir = scratch("movable");
        let file = dir.join("plan.vsdx");
        std::fs::write(&file, b"x").unwrap();
        assert_eq!(not_movable(&file), None);
        let gone = dir.join("gone.vsdx");
        let said = not_movable(&gone).unwrap();
        assert!(said.starts_with("it is no longer in ") && said.contains(&dir.to_string_lossy().to_string()), "{said}");
        let folder = dir.join("folder.vsdx");
        std::fs::create_dir_all(&folder).unwrap();
        assert!(not_movable(&folder).unwrap().contains("folder"), "a folder is never moved");
        #[cfg(unix)]
        {
            let link = dir.join("link.vsdx");
            std::os::unix::fs::symlink(&folder, &link).unwrap();
            assert_eq!(not_movable(&link), None, "a link moves, and what it leads to stays");
        }
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn the_words_show_a_name_and_a_folder_with_no_control_character() {
        let path = Path::new("/tmp/a\u{7}b/pl\u{1b}an.vsdx");
        assert!(!name_of(path).chars().any(char::is_control), "{}", name_of(path));
        assert!(!folder_of(path).chars().any(char::is_control), "{}", folder_of(path));
        assert!(name_of(path).contains("pl") && name_of(path).ends_with("an.vsdx"));
    }

    #[test]
    fn paths_are_compared_as_the_list_compares_them() {
        assert!(same_path(Path::new("/a/plan.vsdx"), Path::new("/a/plan.vsdx")));
        assert!(!same_path(Path::new("/a/plan.vsdx"), Path::new("/b/plan.vsdx")));
        let case_blind = same_path(Path::new("/a/Plan.vsdx"), Path::new("/a/plan.VSDX"));
        assert_eq!(case_blind, cfg!(any(target_os = "windows", target_os = "macos")));
    }

    #[test]
    fn the_bin_has_the_platforms_name() {
        let name = platform_bin_name();
        assert!(name == "Trash" || name == "Recycle Bin", "{name}");
    }
}
