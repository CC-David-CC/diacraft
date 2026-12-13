//! The tests of the recovery window: when a checkpoint is due, what a save retires and what the interval keeps.

use super::*;
use crate::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
use diacraft_engine::Session;
use serde_json::json;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

/// A folder under the temporary folder for one test's store, with a name that is unique to the process and the call, removed when it goes.
pub(super) struct Scratch(PathBuf);

impl Scratch {
    pub(super) fn new(what: &str) -> Scratch {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!("diacraft-recovery-{what}-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::SeqCst)));
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }

    pub(super) fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

fn finish(app: &mut DiacraftApp) {
    let receive = app.recovery.worker.take().unwrap();
    let result = receive.recv_timeout(Duration::from_secs(30)).unwrap();
    app.recovery_finished(result);
}

#[test]
fn recovery_waits_for_the_interval_and_save_retires_the_copy() {
    let root = Scratch::new("window");
    let clock = crate::clock::Clock::manual();
    let prefs = Profile::<WindowPrefs>::in_memory(LocaleSource::Fixed(None));
    let mut app = DiacraftApp::new(Session::isolated(), None).with_prefs(prefs).with_clock(clock.clone()).with_recovery(root.path().to_path_buf());
    let ctx = Context::default();
    app.advance_recovery(&ctx);
    finish(&mut app);
    app.execute("file.new", &json!({})).unwrap();
    clock.advance(Duration::from_secs(600));
    app.advance_recovery(&ctx);
    assert!(app.recovery.slot.is_none() && app.recovery.worker.is_none());
    app.execute("shape.drop", &json!({"page":1,"master":"rectangle","x":2,"y":2})).unwrap();
    app.advance_recovery(&ctx);
    clock.advance(Duration::from_secs(599));
    app.advance_recovery(&ctx);
    assert!(app.recovery.worker.is_none());
    clock.advance(Duration::from_secs(1));
    app.advance_recovery(&ctx);
    finish(&mut app);
    let path = app.recovery.slot.as_ref().unwrap().path().join("drawing.diacraft");
    assert!(path.is_file());
    let own = root.path().join("saved.diacraft");
    app.execute("file.save_as", &json!({"path":own})).unwrap();
    assert!(app.recovery.slot_path.is_none());
    assert!(store::list(root.path()).unwrap().is_empty());
}

#[test]
fn the_options_interval_persists_in_the_profile() {
    let host = Arc::new(MemoryHost::default());
    let (profile, _) = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None));
    let mut app = DiacraftApp::new(Session::isolated(), None).with_prefs(profile);
    app.execute("window.recoveryInterval", &json!({"minutes":0})).unwrap();
    app.flush_prefs();
    let (reopened, _) = Profile::<WindowPrefs>::open_host(host, LocaleSource::Fixed(None));
    assert_eq!(reopened.get().interface.recovery_minutes, 0);
}

/// A copy's time is told as the list of recent drawings tells one: the time of day for today, Yesterday, the date before; details whose time cannot be read show it cut short.
#[test]
fn a_copy_s_time_is_told_as_the_recent_list_tells_one() {
    let now: Timestamp = "2026-12-12T12:00:00Z".parse().unwrap();
    let zone = TimeZone::UTC;
    assert_eq!(saved_words("2026-12-12T09:05:00Z", now, &zone), "09:05");
    assert_eq!(saved_words("2026-12-11T23:59:00Z", now, &zone), "Yesterday");
    assert_eq!(saved_words("2026-11-30T08:00:00Z", now, &zone), "2026-11-30");
    assert_eq!(saved_words("not a time", now, &zone), "not a time");
}

/// A window with its store in `root`, the test's clock and a profile in memory, on a drawing with a shape dropped and a copy written.
fn with_a_copy(root: &Path) -> (DiacraftApp, Context, crate::clock::Clock) {
    let clock = crate::clock::Clock::manual();
    let prefs = Profile::<WindowPrefs>::in_memory(LocaleSource::Fixed(None));
    let mut app = DiacraftApp::new(Session::isolated(), None).with_prefs(prefs).with_clock(clock.clone()).with_recovery(root.to_path_buf());
    let ctx = Context::default();
    app.advance_recovery(&ctx);
    finish(&mut app);
    app.execute("file.new", &json!({})).unwrap();
    app.execute("shape.drop", &json!({"page":1,"master":"rectangle","x":2,"y":2})).unwrap();
    app.advance_recovery(&ctx);
    clock.advance(Duration::from_secs(600));
    app.advance_recovery(&ctx);
    finish(&mut app);
    assert!(app.recovery.slot_path.is_some());
    (app, ctx, clock)
}

/// An interval of 0 writes no copy and retires the one there is, though the drawing still has unsaved changes.
#[test]
fn an_interval_of_zero_retires_the_copy() {
    let root = Scratch::new("window");
    let (mut app, ctx, clock) = with_a_copy(root.path());
    app.execute("window.recoveryInterval", &json!({"minutes": 0})).unwrap();
    app.advance_recovery(&ctx);
    assert!(app.recovery.slot_path.is_none() && app.session().is_dirty());
    clock.advance(Duration::from_secs(7200));
    app.advance_recovery(&ctx);
    assert!(app.recovery.worker.is_none(), "no copy is written");
    assert!(store::list(root.path()).unwrap().is_empty());
}

/// Undo back to the drawing as it was saved leaves nothing to recover: the copy is retired.
#[test]
fn undo_to_the_clean_drawing_retires_the_copy() {
    let root = Scratch::new("window");
    let (mut app, ctx, _clock) = with_a_copy(root.path());
    app.execute("edit.undo", &json!({})).unwrap();
    assert!(!app.session().is_dirty());
    app.advance_recovery(&ctx);
    assert!(app.recovery.slot_path.is_none());
    assert!(store::list(root.path()).unwrap().is_empty());
}

/// Every path under `root` but the store's own lock file, folders and files, as it is on disk now.
fn leftovers(root: &Path) -> Vec<PathBuf> {
    fn walk(folder: &Path, found: &mut Vec<PathBuf>) {
        // A folder that goes while it is read (a thread of the window still takes it away) is listed as far as it was.
        let Ok(entries) = std::fs::read_dir(folder) else { return };
        for entry in entries.flatten() {
            let path = entry.path();
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                walk(&path, found);
            }
            found.push(path);
        }
    }
    let mut found = Vec::new();
    walk(root, &mut found);
    found.retain(|path| path.file_name().is_some_and(|name| name != "recovery.lock"));
    found.sort();
    found
}

/// Another window that holds the store's lock, as it does while it writes a copy: the lock is taken when this returns, and let go when the value drops or `most` has
/// passed. Dropping it waits for the lock to be let go.
struct Other {
    release: Option<mpsc::Sender<()>>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Other {
    fn holding(root: &Path, most: Duration) -> Other {
        let (held_send, held) = mpsc::channel();
        let (release, let_go) = mpsc::channel::<()>();
        let lock = root.join("recovery.lock");
        let thread = std::thread::spawn(move || {
            let file = std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(false).open(lock).unwrap();
            file.lock().unwrap();
            held_send.send(()).unwrap();
            let _ = let_go.recv_timeout(most);
            drop(file);
        });
        held.recv_timeout(Duration::from_secs(30)).unwrap();
        Other { release: Some(release), thread: Some(thread) }
    }
}

impl Drop for Other {
    fn drop(&mut self) {
        drop(self.release.take());
        if let Some(thread) = self.thread.take() {
            thread.join().unwrap();
        }
    }
}

/// The wait of a window that closes, long enough for any test machine: the tests that need the store's lock to come free are not about how long it takes.
const LONG: Duration = Duration::from_secs(60);

/// A drawing closed without saving leaves no copy under the store when the window's end returns, though another window keeps the store's lock for a moment first
/// (it writes a large copy): the window waits for the lock and takes its copy away, in place of a thread that the end of the process would cut short.
#[test]
fn closing_without_saving_takes_the_copy_away_before_the_window_ends() {
    let root = Scratch::new("exit");
    let (mut app, _ctx, _clock) = with_a_copy(root.path());
    assert!(!leftovers(root.path()).is_empty(), "the copy is there while the window works");
    app.recovery.exit_wait = Some(LONG);
    let other = Other::holding(root.path(), Duration::from_millis(150));
    eframe::App::on_exit(&mut app);
    assert_eq!(leftovers(root.path()), Vec::<PathBuf>::new(), "no folder and no file is left when the window's end returns");
    drop(other);
    assert!(store::list(root.path()).unwrap().is_empty(), "the next start offers nothing");
}

/// The same with no other window: the copy is gone when the window's end returns, with no wait on a thread.
#[test]
fn closing_without_saving_leaves_nothing_when_no_window_holds_the_store() {
    let root = Scratch::new("exit");
    let (mut app, _ctx, _clock) = with_a_copy(root.path());
    eframe::App::on_exit(&mut app);
    assert_eq!(leftovers(root.path()), Vec::<PathBuf>::new());
}

/// A store that another window keeps locked past the wait: the window ends all the same, its copy stays marked retired, and the next start offers nothing and
/// takes the copy away.
#[test]
fn a_store_that_stays_locked_leaves_the_copy_marked_retired() {
    let root = Scratch::new("exit");
    let (mut app, _ctx, _clock) = with_a_copy(root.path());
    app.recovery.exit_wait = Some(Duration::from_millis(30));
    let other = Other::holding(root.path(), LONG);
    eframe::App::on_exit(&mut app);
    let slots: Vec<PathBuf> = leftovers(root.path()).into_iter().filter(|path| path.parent() == Some(root.path())).collect();
    assert_eq!(slots.len(), 1, "the copy's folder is there: {slots:?}");
    assert!(slots[0].join("retired").is_file(), "marked retired");
    drop(other);
    assert!(store::list(root.path()).unwrap().is_empty(), "the next start offers nothing");
    assert_eq!(leftovers(root.path()), Vec::<PathBuf>::new(), "and takes the copy away");
}

/// A drawing saved while the store was locked leaves its copy to a thread; closing the window right after waits for that thread: no copy is left either.
#[test]
fn closing_right_after_a_save_waits_for_the_removal_it_began() {
    let root = Scratch::new("exit");
    let own = Scratch::new("exit-drawing");
    let (mut app, _ctx, _clock) = with_a_copy(root.path());
    app.recovery.exit_wait = Some(LONG);
    let other = Other::holding(root.path(), Duration::from_millis(150));
    app.execute("file.save_as", &json!({"path": own.path().join("saved.diacraft")})).unwrap();
    assert!(app.recovery.slot_path.is_none(), "the save retired the copy");
    eframe::App::on_exit(&mut app);
    assert_eq!(leftovers(root.path()), Vec::<PathBuf>::new());
    drop(other);
}

/// A copy that is being written when the window closes has its slot with the worker: the close waits for the write to end, which is kept from publishing by the
/// marker, and takes the slot away.
#[test]
fn closing_while_a_copy_is_being_written_takes_it_away_when_the_write_ends() {
    let root = Scratch::new("exit");
    let (mut app, _ctx, _clock) = with_a_copy(root.path());
    let slot = app.recovery.slot.take().unwrap();
    let version = app.recovery.saved_version.clone();
    let (send, receive) = mpsc::channel();
    app.recovery.worker = Some(receive);
    let worker = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(150));
        let _ = send.send(Finished::Write { slot, version, result: Ok(()) });
    });
    app.recovery.exit_wait = Some(LONG);
    eframe::App::on_exit(&mut app);
    worker.join().unwrap();
    assert_eq!(leftovers(root.path()), Vec::<PathBuf>::new());
}

/// A failed attempt to write a copy still wakes the window for the next one: the deadline moves on when the attempt starts, and no thread's answer follows a
/// failure that comes before the thread. Here the store's folder is a file, so that no slot can be made.
#[test]
fn a_failed_attempt_still_asks_for_a_frame_when_the_next_one_is_due() {
    let dir = Scratch::new("wake");
    let not_a_folder = dir.path().join("not-a-folder");
    std::fs::write(&not_a_folder, b"x").unwrap();
    let clock = crate::clock::Clock::manual();
    let prefs = Profile::<WindowPrefs>::in_memory(LocaleSource::Fixed(None));
    let mut app = DiacraftApp::new(Session::isolated(), None).with_prefs(prefs).with_clock(clock.clone()).with_recovery(not_a_folder);
    let ctx = Context::default();
    let asked = Arc::new(Mutex::new(Vec::<Duration>::new()));
    let seen = Arc::clone(&asked);
    ctx.set_repaint_observer(move |info| seen.lock().unwrap().push(info.delay));
    app.advance_recovery(&ctx);
    finish(&mut app);
    app.execute("file.new", &json!({})).unwrap();
    app.execute("shape.drop", &json!({"page":1,"master":"rectangle","x":2,"y":2})).unwrap();
    app.advance_recovery(&ctx);
    clock.advance(Duration::from_secs(600));
    asked.lock().unwrap().clear();
    app.advance_recovery(&ctx);
    assert!(app.recovery.slot_path.is_none() && app.recovery.worker.is_none(), "no copy was started");
    let asked = asked.lock().unwrap().clone();
    assert!(asked.contains(&Duration::from_secs(600)), "a frame is asked for when the next attempt is due: {asked:?}");
}

/// `count` copies that no window runs, as a crash leaves them.
fn stale_copies(root: &Path, count: u32) {
    for n in 0..count {
        let mut slot = Slot::create(root).unwrap();
        let snapshot = Snapshot { title: format!("Copy {n}"), original: None, saved: format!("2026-12-12T00:00:0{n}Z") };
        slot.write(&snapshot, |path| std::fs::write(path, b"copy")).unwrap();
    }
}

/// Later closes the card, and a Discard that ends after it does not open the card again to show the copies that are left; the Discard of the last copy closes it.
#[test]
fn a_discard_that_ends_after_later_leaves_the_card_closed() {
    let root = Scratch::new("later");
    stale_copies(root.path(), 2);
    let mut app = DiacraftApp::new(Session::isolated(), None).with_recovery(root.path().to_path_buf());
    let ctx = Context::default();
    app.advance_recovery(&ctx);
    finish(&mut app);
    assert!(app.recovery.records.len() == 2 && app.recovery.offers_open, "the start lists both copies in the card");
    app.recovery.offers_open = false;
    let first = app.recovery.records[0].drawing.clone();
    app.recovery_finished(Finished::Discard { path: first, result: Ok(()) });
    assert_eq!(app.recovery.records.len(), 1, "the copy is off the list");
    assert!(!app.recovery.offers_open, "and the card Later closed stays closed");
    app.recovery.offers_open = true;
    let last = app.recovery.records[0].drawing.clone();
    app.recovery_finished(Finished::Discard { path: last, result: Ok(()) });
    assert!(app.recovery.records.is_empty() && !app.recovery.offers_open, "the card has nothing left to show and closes");
}
