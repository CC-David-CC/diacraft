//! What the `.diacraft` tests of the engine share: a scratch folder, a drawing built in code, and the way a session is made to hold one.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, Pkg, VsdxBuilder, shape};
use serde_json::{Value, json};

use crate::run;

/// The clock the tests pin (a day in 2030): a model writer's modified time comes from the session's clock.
pub const PINNED: i64 = 1_900_000_000;
/// [`PINNED`] as the model holds a date: the creation date of a drawing made new with the clock pinned.
pub const PINNED_ISO: &str = "2030-03-17T17:46:40Z";

/// A scratch folder under `TMPDIR`, removed on drop.
pub struct Dir(PathBuf);

impl Dir {
    pub fn new() -> Dir {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        loop {
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!("diacraft-engine-native-{}-{}", std::process::id(), n));
            match std::fs::create_dir(&dir) {
                Ok(()) => break Dir(dir),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("a scratch folder: {e}"),
            }
        }
    }

    pub fn path(&self, name: &str) -> String {
        self.0.join(name).to_str().unwrap().to_owned()
    }

    /// Writes `bytes` as `name` and gives its path.
    pub fn write(&self, name: &str, bytes: &[u8]) -> String {
        std::fs::write(self.0.join(name), bytes).unwrap();
        self.path(name)
    }

    pub fn read(&self, name: &str) -> Vec<u8> {
        std::fs::read(self.0.join(name)).unwrap()
    }

    pub fn files(&self) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(&self.0).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        names.sort();
        names
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A drawing of two pages with a shape of its own and a part nothing models: what a person's file holds.
pub fn vsdx_drawing() -> Vec<u8> {
    VsdxBuilder::new()
        .page(PageSpec::new(1, "First").shapes(&shape(5, r#"<Cell N="Width" V="2.50"/>"#)))
        .page(PageSpec::new(2, "Second"))
        .with(Pkg::new().part_without_override("/foo/bar.dat", b"0123456789").default_type("dat", "application/x-foo"))
        .build()
}

/// The content check of two VSDX files that may differ in the time of a save alone: every Save As writes it, edited or not, so the modified time of
/// `docProps/core.xml` is the one difference allowed.
pub fn same_but_for_the_save_time(first: &[u8], second: &[u8]) {
    let found = diacraft_vsdx::compare_content(first, second, &diacraft_vsdx::Limits::default()).unwrap();
    let time_alone = found.shown.iter().all(|d| d.part == "/docProps/core.xml" && d.path.contains("/modified["));
    assert!(found.count <= 1 && time_alone, "the content differs in more than the time of the save: {:?}", found.shown);
}

/// `doc` with the modified time `of` holds: what an undo after a save gives, since a save is no step of the history and its time stays.
pub fn with_time_of(mut doc: diacraft_doc::Document, of: &diacraft_doc::Document) -> diacraft_doc::Document {
    std::sync::Arc::make_mut(&mut doc.props).modified = of.props.modified.clone();
    doc
}

/// A session with the clock pinned and a blank drawing made with the clock pinned, so that its creation date is [`PINNED_ISO`] and two such drawings are one.
pub fn pinned() -> Session {
    let mut s = Session::isolated();
    s.pin_clock(Some(PINNED));
    run(&mut s, "file.new", json!({}));
    s
}

/// A session with the clock pinned that has opened `path`.
pub fn opened(path: &str) -> Session {
    let mut s = Session::isolated();
    s.pin_clock(Some(PINNED));
    s.execute("file.open", &json!({ "path": path })).unwrap_or_else(|e| panic!("{path} did not open: {e}"));
    s
}

/// A drawing a person made: shapes on the first page, a second page and a theme, so that the file holds all that a drawing does.
pub fn made(s: &mut Session) {
    run(s, "theme.apply", json!({ "theme": "fernwood" }));
    for k in 0..3 {
        run(s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 2.0 + f64::from(k), "y": 3.0 }));
    }
    run(s, "page.add", json!({ "name": "Second" }));
}

/// The result of `file.status`.
pub fn status(s: &mut Session) -> Value {
    run(s, "file.status", json!({}))
}
