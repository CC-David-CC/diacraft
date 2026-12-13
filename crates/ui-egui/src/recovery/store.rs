//! Private, bounded recovery snapshots. Every live slot owns a native file lock.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

const PREFIX: &str = "recovery-";
const LOCK: &str = "live.lock";
const INFO: &str = "drawing.json";
const DRAWING: &str = "drawing.diacraft";
const OTHER_INFO: &str = "drawing-next.json";
const OTHER_DRAWING: &str = "drawing-next.diacraft";
const ACTIVE: &str = "active";
const PENDING_ACTIVE: &str = "pending-active";
const PENDING_INFO: &str = "pending.json";
const PENDING_DRAWING: &str = "pending.diacraft";
const RETIRED: &str = "retired";
const MAX_SLOTS: usize = 32;
const MAX_ENTRIES: usize = 256;
const MAX_DRAWING_BYTES: u64 = diacraft_engine::recovery::MAX_BYTES;
const MAX_TOTAL_BYTES: u64 = 160 * 1024 * 1024;
const MAX_INFO_BYTES: usize = 16 * 1024;
/// How soon a lock that is waited for within a limit is tried again.
const POLL: Duration = Duration::from_millis(10);
const FILES: &[&str] = &[DRAWING, INFO, OTHER_DRAWING, OTHER_INFO, ACTIVE, PENDING_ACTIVE, PENDING_DRAWING, PENDING_INFO, RETIRED];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Checkpoint {
    First,
    Second,
}

impl Checkpoint {
    fn names(self) -> (&'static str, &'static str) {
        match self {
            Self::First => (DRAWING, INFO),
            Self::Second => (OTHER_DRAWING, OTHER_INFO),
        }
    }

    fn alternate(self) -> Self {
        match self {
            Self::First => Self::Second,
            Self::Second => Self::First,
        }
    }

    fn byte(self) -> u8 {
        match self {
            Self::First => b'0',
            Self::Second => b'1',
        }
    }

    /// The pair the byte of an `active` marker names: `0` the first, `1` the second, and any other byte none (a marker is read from disk, so it may hold anything).
    fn of_byte(byte: u8) -> Option<Self> {
        match byte {
            b'0' => Some(Self::First),
            b'1' => Some(Self::Second),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(super) struct Snapshot {
    pub title: String,
    pub original: Option<String>,
    pub saved: String,
}

#[derive(Clone, Debug)]
pub(super) struct Record {
    pub info: Option<Snapshot>,
    pub drawing: PathBuf,
    pub bytes: u64,
    live: bool,
}

pub(super) struct Slot {
    root: PathBuf,
    path: PathBuf,
    live: File,
}

impl Slot {
    pub fn create(root: &Path) -> io::Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        private_dir(root, true)?;
        let guard = root_file(root)?;
        match guard.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => return Err(io::Error::from(io::ErrorKind::WouldBlock)),
            Err(TryLockError::Error(error)) => return Err(error),
        }
        let timestamp = jiff::Timestamp::now().as_millisecond();
        let process = std::process::id();
        for _ in 0..MAX_SLOTS {
            let seq = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = root.join(format!("{PREFIX}{timestamp}-{process}-{seq}"));
            match private_dir(&path, false) {
                Ok(()) => {
                    let live = OpenOptions::new().read(true).write(true).create_new(true).open(path.join(LOCK))?;
                    live.lock()?;
                    return Ok(Self { root: root.to_path_buf(), path, live });
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error),
            }
        }
        Err(io::Error::other("no recovery slot was available"))
    }

    /// Writes and validates sizes before publishing the new copy. The retirement marker
    /// makes a copy undiscoverable even if a save overlaps the final rename.
    pub fn write(&mut self, snapshot: &Snapshot, write_model: impl FnOnce(&Path) -> io::Result<()>) -> io::Result<()> {
        let model = self.path.join(PENDING_DRAWING);
        let metadata = self.path.join(PENDING_INFO);
        let result = (|| {
            // Serialize staging across processes as well as publication. UI slot creation only tries this lock.
            let _guard = root_lock(&self.root)?;
            remove_file(&model)?;
            write_model(&model)?;
            let size = fs::symlink_metadata(&model)?;
            if !size.is_file() || size.len() > MAX_DRAWING_BYTES || size.len() == 0 {
                return Err(io::Error::other("a recovery drawing exceeds the 64 MiB snapshot limit"));
            }
            if self.path.join(RETIRED).exists() {
                return Ok(());
            }
            let info = serde_json::to_vec(snapshot).map_err(io::Error::other)?;
            if info.len() > MAX_INFO_BYTES {
                return Err(io::Error::other("recovery metadata is too large"));
            }
            write_pending(&metadata, &info)?;
            prune(&self.root, &self.path, size.len())?;
            if !self.path.join(RETIRED).exists() {
                let old = active(&self.path);
                let next = old.map_or(Checkpoint::First, Checkpoint::alternate);
                let (drawing, info) = next.names();
                fs::rename(&model, self.path.join(drawing))?;
                fs::rename(&metadata, self.path.join(info))?;
                let active_marker = self.path.join(PENDING_ACTIVE);
                write_pending(&active_marker, &[next.byte()])?;
                fs::rename(&active_marker, self.path.join(ACTIVE))?;
                sync_folder(&self.path)?;
                if let Some(old) = old {
                    let (drawing, info) = old.names();
                    remove_file(&self.path.join(drawing))?;
                    remove_file(&self.path.join(info))?;
                }
            }
            Ok(())
        })();
        result.and(remove_file(&model)).and(remove_file(&metadata))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Marks a copy as obsolete before an intentional close can exit the process. A slot whose folder is gone (removed by hand, or by another window's
    /// clean-up) has nothing left to offer, so it counts as retired: an error here is kept and tried again on every frame.
    pub fn retire(path: &Path) -> io::Result<()> {
        let folder = match fs::symlink_metadata(path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound && name_is_slot(path) => return Ok(()),
            other => other?,
        };
        if !name_is_slot(path) || !folder.is_dir() {
            return Err(io::Error::other("an invalid recovery slot"));
        }
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path.join(RETIRED))
            .and_then(|file| file.sync_all())
            .or_else(|error| if error.kind() == io::ErrorKind::AlreadyExists { Ok(()) } else { Err(error) })?;
        // The marker's entry in the slot's folder is what a power loss would take away, and with it the retirement: it counts only once the folder is synced,
        // also when a retry finds the marker already there.
        sync_folder(path)
    }

    pub fn purge(self) -> io::Result<()> {
        let root = self.root.clone();
        let record = Record { info: None, drawing: self.path.join(DRAWING), bytes: 0, live: false };
        drop(self);
        discard(&root, &record)
    }

    /// [`Slot::purge`], waiting for the store's lock for `bound` at most. The store's lock is taken before the slot's own is let go, so that no scan of another
    /// window can take the folder away in between.
    pub fn purge_within(self, bound: Duration) -> io::Result<()> {
        let _guard = root_lock_within(&self.root, bound)?;
        let root = self.root.clone();
        let record = Record { info: None, drawing: self.path.join(DRAWING), bytes: 0, live: false };
        drop(self);
        discard_locked(&root, &record)
    }
}

fn private_dir(path: &Path, recursive: bool) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(recursive);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt as _;
        builder.mode(0o700);
    }
    builder.create(path)?;
    if !fs::symlink_metadata(path)?.is_dir() {
        return Err(io::Error::other("the recovery folder is not a private directory"));
    }
    Ok(())
}

/// Makes the entries of a folder durable, where a folder can be opened to be synced (Unix); nothing to do elsewhere.
fn sync_folder(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        File::open(path)?.sync_all()
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        Ok(())
    }
}

fn write_pending(path: &Path, bytes: &[u8]) -> io::Result<()> {
    remove_file(path)?;
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

fn active(path: &Path) -> Option<Checkpoint> {
    let path = path.join(ACTIVE);
    if !fs::symlink_metadata(&path).is_ok_and(|meta| meta.is_file() && meta.len() == 1) {
        return None;
    }
    let mut byte = [0];
    File::open(path).ok()?.read_exact(&mut byte).ok()?;
    let [byte] = byte;
    Checkpoint::of_byte(byte)
}

fn complete(path: &Path) -> Option<Checkpoint> {
    let active = active(path)?;
    let has_file = |checkpoint: Checkpoint, metadata: bool| {
        let (drawing, info) = checkpoint.names();
        fs::symlink_metadata(path.join(if metadata { info } else { drawing })).is_ok_and(|meta| meta.is_file())
    };
    if has_file(active, false) {
        Some(active)
    } else {
        // A storage device may have replayed an older directory entry after an interrupted flush.
        // Salvage the complete other pair rather than suppressing it or borrowing its metadata.
        let backup = active.alternate();
        (has_file(backup, false) && has_file(backup, true)).then_some(backup)
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        // Do not remove committed snapshots on an unclean shutdown.
        // The lifetime of this file lock identifies a live window to other processes.
        let _ = self.live.unlock();
    }
}

fn root_lock(root: &Path) -> io::Result<File> {
    let file = root_file(root)?;
    file.lock()?;
    Ok(file)
}

/// The store's lock, waited for for `bound` at most: a window that closes must not wait without a limit for another window that writes a copy. A lock that is
/// still held when the time is out is the error `TimedOut`.
fn root_lock_within(root: &Path, bound: Duration) -> io::Result<File> {
    let file = root_file(root)?;
    let until = Deadline::after(bound);
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(file),
            Err(TryLockError::WouldBlock) => {}
            Err(TryLockError::Error(error)) => return Err(error),
        }
        if !until.pause() {
            return Err(io::Error::new(io::ErrorKind::TimedOut, "the recovery folder is in use by another window"));
        }
    }
}

/// A time limit on the machine's own clock, for a wait on the thread of a window that is closing: no frame runs then, so the window's clock does not move. This
/// file is the one that reads the machine's time for it.
#[derive(Clone, Copy)]
pub(super) struct Deadline(Instant);

impl Deadline {
    /// The limit `wait` from now (now, if that time cannot be told).
    pub(super) fn after(wait: Duration) -> Deadline {
        let now = Instant::now();
        Deadline(now.checked_add(wait).unwrap_or(now))
    }

    /// The time left, none once the limit has passed.
    pub(super) fn left(self) -> Duration {
        self.0.saturating_duration_since(Instant::now())
    }

    /// Waits a step of at most [`POLL`] on the way to the limit: whether there was time left to wait. The loop that waits with it ends when the time is out.
    pub(super) fn pause(self) -> bool {
        let left = self.left();
        if left.is_zero() {
            return false;
        }
        std::thread::sleep(left.min(POLL));
        true
    }
}

fn root_file(root: &Path) -> io::Result<File> {
    if !fs::symlink_metadata(root)?.is_dir() {
        return Err(io::Error::other("the recovery folder is not a private directory"));
    }
    let path = root.join("recovery.lock");
    if fs::symlink_metadata(&path).is_ok_and(|meta| !meta.is_file()) {
        return Err(io::Error::other("the recovery folder has an invalid lock"));
    }
    OpenOptions::new().read(true).write(true).create(true).truncate(false).open(path)
}

fn name_is_slot(path: &Path) -> bool {
    path.file_name().and_then(|name| name.to_str()).is_some_and(slot_name)
}

/// Whether `name`, a folder's name as the store lists it from disk, is a slot's: `recovery-` and then 1 to 80 digits and hyphens. Such a name holds no dot,
/// slash or other separator, so a slot can never name a folder outside the store's root.
fn slot_name(name: &str) -> bool {
    name.strip_prefix(PREFIX).is_some_and(|id| !id.is_empty() && id.len() <= 80 && id.bytes().all(|byte| byte.is_ascii_digit() || byte == b'-'))
}

fn remove_file(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

fn slot_paths(root: &Path) -> io::Result<Vec<PathBuf>> {
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut paths = Vec::new();
    for (count, entry) in entries.enumerate() {
        if count == MAX_ENTRIES {
            return Err(io::Error::other("the recovery folder has too many entries"));
        }
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() && name_is_slot(&path) {
            paths.push(path);
        }
    }
    Ok(paths)
}

fn stale_slot(path: &Path) -> io::Result<Option<File>> {
    let lock = path.join(LOCK);
    if !fs::symlink_metadata(&lock).is_ok_and(|meta| meta.is_file()) {
        return Ok(None);
    }
    let file = OpenOptions::new().read(true).write(true).open(lock)?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

fn info(path: &Path) -> Option<Snapshot> {
    if !fs::symlink_metadata(path).is_ok_and(|meta| meta.is_file() && meta.len() <= MAX_INFO_BYTES as u64) {
        return None;
    }
    let mut file = File::open(path).ok()?.take(MAX_INFO_BYTES as u64 + 1);
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).ok()?;
    if bytes.len() > MAX_INFO_BYTES {
        return None;
    }
    let mut snapshot: Snapshot = serde_json::from_slice(&bytes).ok()?;
    snapshot.title = diacraft_engine::shown(&snapshot.title, 128);
    snapshot.original = snapshot.original.as_deref().map(|name| diacraft_engine::shown(name, 2048));
    snapshot.saved = snapshot.saved.parse::<jiff::Timestamp>().ok()?.to_string();
    Some(snapshot)
}

fn records(root: &Path, excluding: Option<&Path>, live: bool) -> io::Result<Vec<Record>> {
    let mut found = Vec::new();
    for path in slot_paths(root)? {
        if excluding == Some(path.as_path()) {
            continue;
        }
        let unlocked = match stale_slot(&path) {
            Ok(unlocked) => unlocked,
            Err(error) => {
                log::warn!("a recovery slot is unreadable: {error}");
                continue;
            }
        };
        if path.join(RETIRED).exists() {
            if let Some(lock) = unlocked {
                drop(lock);
                let record = Record { info: None, drawing: path.join(DRAWING), bytes: 0, live: false };
                // A previous process may have exited before it finished deleting the obsolete slot.
                let _ = discard_locked(root, &record);
            }
            continue;
        }
        if unlocked.is_none() && !live {
            continue;
        }
        let checkpoint = complete(&path);
        let (drawing, metadata) = checkpoint.unwrap_or(Checkpoint::First).names();
        let drawing = path.join(drawing);
        if checkpoint.is_some()
            && let Ok(meta) = fs::symlink_metadata(&drawing)
            && meta.is_file()
        {
            if let Some(checkpoint) = checkpoint.filter(|_| unlocked.is_some()) {
                let (stale_drawing, stale_info) = checkpoint.alternate().names();
                for name in [stale_drawing, stale_info, PENDING_DRAWING, PENDING_INFO, PENDING_ACTIVE] {
                    // This slot is not in use. A failed cleanup is retried when it is scanned again.
                    let _ = remove_file(&path.join(name));
                }
            }
            let info = if meta.len() <= MAX_DRAWING_BYTES { info(&path.join(metadata)) } else { None };
            found.push(Record { info, drawing, bytes: meta.len(), live: unlocked.is_none() });
        } else if let Some(lock) = unlocked {
            drop(lock);
            let record = Record { info: None, drawing, bytes: 0, live: false };
            // An unclean shutdown before publication must not leave unbounded staging files.
            let _ = discard_locked(root, &record);
        } else if !path.join(LOCK).exists() {
            // Slot creation also holds the root lock, so this cannot be a newly live slot.
            let _ = fs::remove_dir(&path);
        }
    }
    // IDs have timestamp prefixes and remain a stable fallback when metadata is damaged.
    found.sort_by(|a, b| {
        let time = |record: &Record| record.info.as_ref().and_then(|info| info.saved.parse::<jiff::Timestamp>().ok());
        time(b).cmp(&time(a)).then_with(|| b.drawing.cmp(&a.drawing))
    });
    Ok(found)
}

pub(super) fn list(root: &Path) -> io::Result<Vec<Record>> {
    match fs::symlink_metadata(root) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        other => other?,
    };
    let _guard = root_lock(root)?;
    records(root, None, false)
}

/// Keep an old snapshot live until the recovered drawing is saved or intentionally replaced.
pub(super) fn lease(root: &Path, record: &Record) -> io::Result<File> {
    let _guard = root_lock(root)?;
    let path = validated_path(root, record)?;
    let lock = stale_slot(path)?.ok_or_else(|| io::Error::other("the recovery belongs to a running window"))?;
    let selected = complete(path).map(|selection| path.join(selection.names().0));
    if path.join(RETIRED).exists()
        || selected.as_ref() != Some(&record.drawing)
        || !fs::symlink_metadata(&record.drawing).is_ok_and(|meta| meta.is_file())
    {
        return Err(io::Error::other("the recovery copy no longer exists"));
    }
    Ok(lock)
}

/// Only a recovery slot known to the private root can be discarded. Other files are left untouched.
pub(super) fn discard(root: &Path, record: &Record) -> io::Result<()> {
    let _guard = root_lock(root)?;
    discard_locked(root, record)
}

/// [`discard`], waiting for the store's lock for `bound` at most.
pub(super) fn discard_within(root: &Path, record: &Record, bound: Duration) -> io::Result<()> {
    let _guard = root_lock_within(root, bound)?;
    discard_locked(root, record)
}

fn discard_locked(root: &Path, record: &Record) -> io::Result<()> {
    let path = validated_path(root, record)?;
    let lock = stale_slot(path)?.ok_or_else(|| io::Error::other("the recovery belongs to a running window"))?;
    for name in FILES {
        remove_file(&path.join(name))?;
    }
    drop(lock);
    remove_file(&path.join(LOCK))?;
    fs::remove_dir(path)
}

fn validated_path<'a>(root: &Path, record: &'a Record) -> io::Result<&'a Path> {
    let path = record.drawing.parent().ok_or_else(|| io::Error::other("an invalid recovery slot"))?;
    if !matches!(record.drawing.file_name().and_then(|name| name.to_str()), Some(DRAWING | OTHER_DRAWING))
        || path.parent() != Some(root)
        || !name_is_slot(path)
        || !fs::symlink_metadata(path).is_ok_and(|meta| meta.is_dir())
    {
        return Err(io::Error::other("an invalid recovery slot"));
    }
    Ok(path)
}

fn prune(root: &Path, writing: &Path, bytes: u64) -> io::Result<()> {
    let mut copies = records(root, Some(writing), true)?;
    let mut total = copies.iter().fold(bytes, |total, record| total.saturating_add(record.bytes));
    // The copies of running windows stay whatever is done: when the new one would not fit beside them, no stale copy is taken away for it.
    let (running, running_bytes) = copies
        .iter()
        .filter(|record| record.live)
        .fold((0_usize, bytes), |(count, sum), record| (count.saturating_add(1), sum.saturating_add(record.bytes)));
    if running >= MAX_SLOTS || running_bytes > MAX_TOTAL_BYTES {
        return Err(io::Error::other("other windows are using the recovery storage limit"));
    }
    while copies.len() >= MAX_SLOTS || total > MAX_TOTAL_BYTES {
        let Some(index) = copies.iter().rposition(|record| !record.live) else {
            return Err(io::Error::other("other windows are using the recovery storage limit"));
        };
        let old = copies.remove(index);
        // Another process may have opened a slot since collecting the list. Never remove a live copy.
        if discard_locked(root, &old).is_ok() {
            total = total.saturating_sub(old.bytes);
        } else {
            return Err(io::Error::other("other windows are using the recovery storage limit"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;

#[cfg(kani)]
mod kani_proofs;
