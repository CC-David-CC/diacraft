//! The tests of the recovery copies of a drawing: a copy written and read back opens dirty, with no file and no undo step.

use super::*;
use serde_json::json;

/// A scratch folder that goes when the test ends, with a name unique to the process and the call.
struct Scratch(std::path::PathBuf);

impl Scratch {
    fn new(what: &str) -> Scratch {
        static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("diacraft-engine-recovery-{what}-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

#[test]
fn recovered_drawing_is_dirty_unbound_and_has_no_undo_step() {
    let mut session = crate::Session::isolated();
    session.execute("file.new", &json!({})).unwrap();
    assert!(session.recovery_capture().is_none());
    session.execute("shape.drop", &json!({"page":1,"master":"rectangle","x":2,"y":2})).unwrap();
    let capture = session.recovery_capture().unwrap();
    let root = Scratch::new("round-trip");
    let path = root.0.join("drawing.diacraft");
    capture.write(&path).unwrap();
    assert!(session.is_dirty());
    let loaded = read(&path).unwrap();
    session.accept_recovery(loaded).unwrap();
    assert_eq!(session.document().unwrap().title.as_ref(), "Untitled", "the drawing's own title, which a save writes");
    assert_eq!(session.document().unwrap().first_foreground_page().unwrap().shapes.len(), 1);
    assert!(session.is_dirty());
    assert!(session.path().is_none());
    assert!(session.execute("edit.undo", &json!({})).is_err());
}

/// A copy is written only to a new file: a path that holds a file already is refused, and that file is left as it was.
#[test]
fn a_copy_never_replaces_a_file() {
    let mut session = crate::Session::isolated();
    session.execute("file.new", &json!({})).unwrap();
    session.execute("shape.drop", &json!({"page":1,"master":"rectangle","x":2,"y":2})).unwrap();
    let capture = session.recovery_capture().unwrap();
    let root = Scratch::new("no-replace");
    let path = root.0.join("drawing.diacraft");
    std::fs::write(&path, b"someone's file").unwrap();
    assert!(capture.write(&path).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), b"someone's file");
}

/// A copy that is damaged, or larger than a copy may be, is refused in words and opens nothing; a larger one is refused before its bytes are read.
#[test]
fn a_damaged_or_oversized_copy_is_refused_in_words() {
    let root = Scratch::new("refused");
    let damaged = root.0.join("damaged.diacraft");
    std::fs::write(&damaged, b"PK\x03\x04 not a drawing").unwrap();
    let words = read(&damaged).err().unwrap();
    assert!(!words.is_empty());
    let large = root.0.join("large.diacraft");
    // A sparse file: its size is past the limit, and no byte of it is written.
    std::fs::File::create(&large).unwrap().set_len(MAX_BYTES + 1).unwrap();
    let words = read(&large).err().unwrap();
    assert!(!words.is_empty());
    assert!(read(&root.0.join("missing.diacraft")).is_err(), "a copy that is gone is refused too");
}
