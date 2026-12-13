//! The tests of the recovery store: what a slot publishes, hides while its window lives, keeps after a crash and discards.

use super::*;
use crate::recovery::tests::Scratch;
use std::io::Write;

/// Removes every file of the slot's copy, as a damaged store would have lost them, and keeps its lock.
fn clear(slot: &Slot) -> io::Result<()> {
    for name in FILES {
        remove_file(&slot.path.join(name))?;
    }
    Ok(())
}

#[test]
fn committed_copy_is_hidden_while_live_and_can_be_reopened_after_a_crash() {
    let temp = Scratch::new("store");
    let root = temp.path();
    let mut slot = Slot::create(root).unwrap();
    let snapshot =
        Snapshot { title: "Test drawing".to_owned(), original: Some("plan.diacraft".to_owned()), saved: "2026-12-12T00:00:00Z".parse().unwrap() };
    slot.write(&snapshot, |path| fs::File::create(path)?.write_all(b"round-trip payload")).unwrap();
    assert!(list(root).unwrap().is_empty(), "a live window's copy is not offered");
    drop(slot);
    let records = list(root).unwrap();
    let record = records.first().unwrap();
    assert_eq!(record.info.as_ref().unwrap().title, "Test drawing");
    assert_eq!(fs::read(&record.drawing).unwrap(), b"round-trip payload");
    discard(root, record).unwrap();
    assert!(list(root).unwrap().is_empty());
}

#[test]
fn clearing_a_live_copy_and_damaged_state_are_independent() {
    let temp = Scratch::new("store");
    let root = temp.path();
    let mut slot = Slot::create(root).unwrap();
    let snapshot = Snapshot { title: "Changed".to_owned(), original: None, saved: "2026-12-12T00:00:00Z".parse().unwrap() };
    slot.write(&snapshot, |path| fs::File::create(path)?.write_all(b"copy")).unwrap();
    clear(&slot).unwrap();
    let damaged = Slot::create(root).unwrap();
    let path = damaged.path.clone();
    drop(damaged);
    fs::write(path.join(INFO), b"malformed").unwrap();
    fs::write(path.join(DRAWING), b"copy").unwrap();
    fs::write(path.join(ACTIVE), b"0").unwrap();
    drop(slot);
    let records = list(root).unwrap();
    assert_eq!(records.len(), 1);
    assert!(records[0].info.is_none());
    discard(root, &records[0]).unwrap();
}

#[test]
fn a_save_while_the_package_is_writing_cannot_publish_stale_data() {
    let temp = Scratch::new("store");
    let pane = temp.path();
    let mut slot = Slot::create(pane).unwrap();
    let path = slot.path().to_path_buf();
    let snapshot = Snapshot { title: "Work".to_owned(), original: None, saved: "2026-12-12T00:00:00Z".to_owned() };
    slot.write(&snapshot, |target| fs::File::create(target)?.write_all(b"old")).unwrap();
    slot.write(&snapshot, |target| {
        fs::File::create(target)?.write_all(b"new")?;
        Slot::retire(&path)
    })
    .unwrap();
    drop(slot);
    assert!(list(pane).unwrap().is_empty());
}

#[test]
fn a_crash_before_the_active_marker_keeps_the_last_complete_pair() {
    let temp = Scratch::new("store");
    let root = temp.path();
    let mut slot = Slot::create(root).unwrap();
    let snapshot = Snapshot { title: "Complete".to_owned(), original: None, saved: "2026-12-12T00:00:00Z".to_owned() };
    slot.write(&snapshot, |target| fs::File::create(target)?.write_all(b"complete")).unwrap();
    let path = slot.path().to_path_buf();
    fs::write(path.join(OTHER_DRAWING), b"incomplete").unwrap();
    fs::write(path.join(OTHER_INFO), b"bad metadata").unwrap();
    drop(slot);
    let result = list(root).unwrap();
    let recovery = result.first().unwrap();
    assert_eq!(recovery.info.as_ref().unwrap().title, "Complete");
    assert_eq!(fs::read(&recovery.drawing).unwrap(), b"complete");
    assert!(!path.join(OTHER_DRAWING).exists());
    assert!(!path.join(OTHER_INFO).exists());
}

#[test]
fn a_replayed_marker_with_a_missing_payload_salvages_the_other_complete_pair() {
    let temp = Scratch::new("store");
    let root = temp.path();
    let mut slot = Slot::create(root).unwrap();
    let older = Snapshot { title: "Older".to_owned(), original: None, saved: "2026-12-12T00:00:00Z".to_owned() };
    let newer = Snapshot { title: "Newer".to_owned(), original: None, saved: "2026-12-12T00:10:00Z".to_owned() };
    slot.write(&older, |target| fs::File::create(target)?.write_all(b"old")).unwrap();
    slot.write(&newer, |target| fs::File::create(target)?.write_all(b"new")).unwrap();
    fs::write(slot.path().join(ACTIVE), b"0").unwrap();
    drop(slot);
    let result = list(root).unwrap();
    let recovery = result.first().unwrap();
    assert_eq!(recovery.info.as_ref().unwrap().title, "Newer");
    let lease = lease(root, recovery).unwrap();
    assert_eq!(fs::read(&recovery.drawing).unwrap(), b"new");
    assert!(list(root).unwrap().is_empty());
    drop(lease);
}

/// A slot whose folder was removed from outside (by hand, or by another window's clean-up) holds nothing to offer: retiring it is no error, so a save
/// or a close does not keep trying, and saying it could not, on every frame.
#[test]
fn retiring_a_slot_whose_folder_is_gone_is_no_error() {
    let temp = Scratch::new("store");
    let root = temp.path();
    let mut slot = Slot::create(root).unwrap();
    let snapshot = Snapshot { title: "Gone".to_owned(), original: None, saved: "2026-12-12T00:00:00Z".to_owned() };
    slot.write(&snapshot, |path| fs::File::create(path)?.write_all(b"copy")).unwrap();
    let path = slot.path().to_path_buf();
    drop(slot);
    fs::remove_dir_all(&path).unwrap();
    Slot::retire(&path).unwrap();
    assert!(Slot::retire(&root.join("not-a-slot")).is_err(), "a folder that is not a slot's is still refused");
    assert!(list(root).unwrap().is_empty());
}

/// The byte of an `active` marker names a pair only when it is `0` or `1`; the name of a slot's folder is `recovery-` and digits and hyphens.
#[test]
fn a_marker_byte_and_a_folder_name_are_read_strictly() {
    assert!(Checkpoint::of_byte(b'0') == Some(Checkpoint::First));
    assert!(Checkpoint::of_byte(b'1') == Some(Checkpoint::Second));
    assert!(Checkpoint::of_byte(b'2').is_none() && Checkpoint::of_byte(0).is_none());
    assert!(slot_name("recovery-1765497600000-42-0"));
    for name in ["recovery-", "recovery-..", "recovery-1/2", "recovery-1.2", "Recovery-1", "recovery-1\\2", "other-1"] {
        assert!(!slot_name(name), "{name}");
    }
    assert!(!slot_name(&format!("recovery-{}", "1".repeat(81))));
}

/// A copy written as `title` at second `second` of a minute, by a slot that then ends as a crashed window's does.
fn stale_copy(root: &Path, title: &str, second: u32, bytes: u64) {
    let mut slot = Slot::create(root).unwrap();
    let snapshot = Snapshot { title: title.to_owned(), original: None, saved: format!("2026-12-12T00:00:{second:02}Z") };
    // A sparse file: its size is what is counted, and no byte of it is written.
    slot.write(&snapshot, |path| fs::File::create(path)?.set_len(bytes)).unwrap();
}

fn titles(root: &Path) -> Vec<String> {
    list(root).unwrap().iter().map(|record| record.info.as_ref().unwrap().title.clone()).collect()
}

/// The store holds at most 32 copies: a new one takes the place of the oldest that no window runs.
#[test]
fn a_full_store_lets_its_oldest_copy_go() {
    let temp = Scratch::new("store");
    let root = temp.path();
    for n in 0..MAX_SLOTS {
        stale_copy(root, &n.to_string(), u32::try_from(n).unwrap(), 4);
    }
    assert_eq!(list(root).unwrap().len(), MAX_SLOTS);
    stale_copy(root, "new", 59, 4);
    let kept = titles(root);
    assert_eq!(kept.len(), MAX_SLOTS);
    assert!(kept.contains(&"new".to_owned()) && !kept.contains(&"0".to_owned()), "{kept:?}");
}

/// The copies together hold at most 160 MB: one that would pass it takes the place of the oldest copies, and a drawing past 64 MB is never published.
#[test]
fn the_store_keeps_to_its_sizes() {
    let temp = Scratch::new("store");
    let root = temp.path();
    stale_copy(root, "first", 1, MAX_DRAWING_BYTES);
    stale_copy(root, "second", 2, MAX_DRAWING_BYTES);
    stale_copy(root, "third", 3, MAX_DRAWING_BYTES);
    assert_eq!(titles(root), ["third", "second"], "three of 64 MiB pass 160 MiB: the oldest went");
    let mut slot = Slot::create(root).unwrap();
    let snapshot = Snapshot { title: "large".to_owned(), original: None, saved: "2026-12-12T00:01:00Z".to_owned() };
    assert!(slot.write(&snapshot, |path| fs::File::create(path)?.set_len(MAX_DRAWING_BYTES + 1)).is_err());
    let long = Snapshot { title: "x".repeat(MAX_INFO_BYTES), original: None, saved: "2026-12-12T00:01:00Z".to_owned() };
    assert!(slot.write(&long, |path| fs::File::create(path)?.write_all(b"copy")).is_err(), "details past 16 KB");
    drop(slot);
    assert_eq!(titles(root), ["third", "second"], "neither was published, and no staging file is left: {:?}", fs::read_dir(root).unwrap().count());
}

/// A running window's copy is never deleted to make room: with 32 live copies a new one is refused, and they all stay.
#[test]
fn a_running_window_s_copy_is_never_let_go_for_room() {
    let temp = Scratch::new("store");
    let root = temp.path();
    let mut live = Vec::new();
    for n in 0..MAX_SLOTS {
        let mut slot = Slot::create(root).unwrap();
        let snapshot = Snapshot { title: n.to_string(), original: None, saved: "2026-12-12T00:00:00Z".to_owned() };
        slot.write(&snapshot, |path| fs::File::create(path)?.write_all(b"copy")).unwrap();
        live.push(slot);
    }
    let mut slot = Slot::create(root).unwrap();
    let snapshot = Snapshot { title: "new".to_owned(), original: None, saved: "2026-12-12T00:00:01Z".to_owned() };
    assert!(slot.write(&snapshot, |path| fs::File::create(path)?.write_all(b"copy")).is_err());
    drop(slot);
    drop(live);
    assert_eq!(list(root).unwrap().len(), MAX_SLOTS, "every running window's copy is there after they end");
}

/// A lock that is held is waited for within the limit and no longer, and is taken once it is let go, even with no time to wait.
#[test]
fn the_store_s_lock_is_waited_for_within_a_limit() {
    let temp = Scratch::new("store");
    let root = temp.path();
    let held = root_lock(root).unwrap();
    for bound in [Duration::ZERO, Duration::from_millis(20)] {
        assert_eq!(root_lock_within(root, bound).unwrap_err().kind(), io::ErrorKind::TimedOut, "{bound:?}");
    }
    drop(held);
    assert!(root_lock_within(root, Duration::ZERO).is_ok());
}

/// Taking a copy away within a limit does it when the lock is free, and when it is not leaves the copy whole and marked retired, for the next start.
#[test]
fn a_copy_is_taken_away_within_a_limit_or_left_whole() {
    let temp = Scratch::new("store");
    let root = temp.path();
    let snapshot = Snapshot { title: "Closed".to_owned(), original: None, saved: "2026-12-12T00:00:00Z".to_owned() };
    let mut slot = Slot::create(root).unwrap();
    slot.write(&snapshot, |path| fs::File::create(path)?.write_all(b"copy")).unwrap();
    let path = slot.path().to_path_buf();
    Slot::retire(&path).unwrap();
    let held = root_lock(root).unwrap();
    assert_eq!(slot.purge_within(Duration::from_millis(20)).unwrap_err().kind(), io::ErrorKind::TimedOut);
    assert!(path.join(DRAWING).is_file() && path.join(RETIRED).is_file(), "the copy is whole and marked retired");
    drop(held);
    assert!(list(root).unwrap().is_empty(), "the next start offers nothing");
    assert!(!path.exists(), "and has taken it away");

    let mut slot = Slot::create(root).unwrap();
    slot.write(&snapshot, |path| fs::File::create(path)?.write_all(b"copy")).unwrap();
    let path = slot.path().to_path_buf();
    slot.purge_within(Duration::from_millis(20)).unwrap();
    assert!(!path.exists(), "with the lock free the copy is gone when the call returns");

    stale_copy(root, "left", 5, 4);
    let record = list(root).unwrap().remove(0);
    let held = root_lock(root).unwrap();
    assert_eq!(discard_within(root, &record, Duration::from_millis(20)).unwrap_err().kind(), io::ErrorKind::TimedOut);
    assert!(record.drawing.is_file());
    drop(held);
    discard_within(root, &record, Duration::from_millis(20)).unwrap();
    assert!(!record.drawing.exists());
}

/// A new copy that cannot fit beside the copies of running windows takes no stale copy away for room it would not get.
#[test]
fn a_stale_copy_stays_when_the_new_one_would_not_fit_anyway() {
    let temp = Scratch::new("store");
    let root = temp.path();
    stale_copy(root, "stale", 1, 4);
    let mut live = Vec::new();
    for n in 0..2 {
        let mut slot = Slot::create(root).unwrap();
        let snapshot = Snapshot { title: format!("live {n}"), original: None, saved: "2026-12-12T00:00:30Z".to_owned() };
        slot.write(&snapshot, |path| fs::File::create(path)?.set_len(MAX_DRAWING_BYTES)).unwrap();
        live.push(slot);
    }
    let mut third = Slot::create(root).unwrap();
    let snapshot = Snapshot { title: "third".to_owned(), original: None, saved: "2026-12-12T00:00:40Z".to_owned() };
    assert!(third.write(&snapshot, |path| fs::File::create(path)?.set_len(MAX_DRAWING_BYTES)).is_err(), "no room beside two running windows' copies");
    drop(third);
    drop(live);
    let kept = titles(root);
    assert!(kept.contains(&"stale".to_owned()), "the stale copy was not taken away for nothing: {kept:?}");
}

/// A retirement is reported only once the slot's folder is synced, whether the marker is new or a retry finds it: a folder that can be written and entered but
/// not opened for reading cannot be synced.
#[cfg(unix)]
#[test]
fn a_retirement_is_reported_only_when_its_folder_was_synced() {
    use std::os::unix::fs::PermissionsExt as _;
    let temp = Scratch::new("store");
    let root = temp.path();
    let slot = Slot::create(root).unwrap();
    let path = slot.path().to_path_buf();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o300)).unwrap();
    // A person who may open any folder (the superuser) cannot be kept out of this one: the test has nothing to show.
    let opens_anyway = fs::File::open(&path).is_ok();
    let first = Slot::retire(&path);
    let retry = Slot::retire(&path);
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
    if !opens_anyway {
        assert!(first.is_err(), "the new marker's folder could not be synced: {first:?}");
        assert!(retry.is_err(), "nor could it when the retry found the marker: {retry:?}");
    }
    Slot::retire(&path).unwrap();
    drop(slot);
}
