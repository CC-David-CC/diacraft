//! Owner ruling of 2026-12-09: every build carries DejaVu Sans, Regular and Bold, the face DiaCraft's own themes
//! name for a drawing's words (Inkstone, Fernwood), so those words are measured and broken into lines alike on every machine and in
//! the browser. The files are the upstream ones of release 2.37, unchanged (the xtask test holds their sizes and digests).

use diacraft_fonts::synth::SynthFont;
use diacraft_fonts::{FontDb, MatchKind};

use crate::{BOLD, REGULAR, bundled};

/// The committed files.
const REGULAR_FILE: &[u8] = include_bytes!("../../faces/dejavu/DejaVuSans.ttf");
const BOLD_FILE: &[u8] = include_bytes!("../../faces/dejavu/DejaVuSans-Bold.ttf");

#[test]
fn the_bundled_faces_draw_dejavu_sans_in_its_own_regular_and_bold() {
    let db = bundled();
    assert!(db.families().iter().any(|f| f == "DejaVu Sans"), "{:?}", db.families());
    for (style, file, name) in [(REGULAR, REGULAR_FILE, "regular"), (BOLD, BOLD_FILE, "bold")] {
        let found = db.resolve("DejaVu Sans", style);
        assert_eq!((found.kind, found.face.family()), (MatchKind::Named, "DejaVu Sans"), "{name}");
        assert!(!found.synthetic_bold && !found.synthetic_italic, "{name}: the face itself, nothing made up");
        assert_eq!(found.face.data(), file, "{name}: the upstream file, unchanged: no subset and no rewrite");
        assert!(found.face.may_embed(), "{name}: a PDF may carry a subset of it");
    }
    // The name in any case, as a drawing may write it.
    assert_eq!(db.resolve("dejavu sans", BOLD).face.data(), BOLD_FILE);
}

#[test]
fn names_that_do_not_ask_for_dejavu_sans_keep_the_faces_they_had() {
    let db = bundled();
    // The default of the sans class among the bundled faces stays Ubuntu Light, and a monospace name stays with Hack.
    for name in ["", "0", "Arial", "Calibri", "Segoe UI", "Zapfino", "Verdana"] {
        assert_ne!(db.resolve(name, REGULAR).face.family(), "DejaVu Sans", "{name:?}");
    }
    assert_eq!(db.default_family().as_deref(), Some("Ubuntu"));
    assert_eq!(db.resolve("DejaVu Sans Mono", REGULAR).face.family(), "Hack");
}

#[test]
fn a_dejavu_sans_of_the_machine_comes_before_the_one_every_build_carries() {
    // Two machines' font folders: one with a face of the name (a regular one, as a machine's DejaVu Sans is), one without. A face of a
    // folder is read when it is first drawn, so the folders stay until the lookups are done.
    let base = std::env::temp_dir().join(format!("diacraft-fonts-dejavu-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let (has, lacks) = (base.join("has"), base.join("lacks"));
    std::fs::create_dir_all(&has).expect("a folder");
    std::fs::create_dir_all(&lacks).expect("a folder");
    std::fs::write(has.join("machine.ttf"), SynthFont::new("DejaVu Sans").ascii(640).build()).expect("write");
    std::fs::write(lacks.join("other.ttf"), SynthFont::new("Other Sans").ascii(500).build()).expect("write");
    let with_one = FontDb::with_font_dirs(std::slice::from_ref(&has));
    let without = FontDb::with_font_dirs(std::slice::from_ref(&lacks));
    // A machine that has a face of the name draws it, as an installed face comes before a bundled one of the same weight and width.
    let mine = with_one.resolve("DejaVu Sans", REGULAR);
    // A machine without one draws the carried face, not a stand-in of another width.
    let carried = without.resolve("DejaVu Sans", BOLD);
    let other = without.families().iter().any(|f| f == "Other Sans");
    let _ = std::fs::remove_dir_all(&base);
    assert_eq!((mine.kind, mine.face.family()), (MatchKind::Named, "DejaVu Sans"));
    assert_ne!(mine.face.data(), REGULAR_FILE, "the machine's own face");
    assert!(other, "the machine's other face is read: {:?}", without.families());
    assert_eq!((carried.kind, carried.face.data()), (MatchKind::Named, BOLD_FILE));
}

#[test]
fn only_the_carried_faces_are_told_apart_from_the_machines() {
    let db = bundled();
    assert!(diacraft_fonts::is_carried_dejavu_sans(&db.resolve("DejaVu Sans", REGULAR).face));
    assert!(diacraft_fonts::is_carried_dejavu_sans(&db.resolve("DejaVu Sans", BOLD).face));
    assert!(!diacraft_fonts::is_carried_dejavu_sans(&db.resolve("Hack", REGULAR).face));
    // A copy of the same bytes handed in at run time is not the carried face: it is the caller's.
    let mut added = FontDb::empty();
    assert_eq!(added.add_font_data(REGULAR_FILE.to_vec()).added, 1);
    assert!(!diacraft_fonts::is_carried_dejavu_sans(&added.resolve("DejaVu Sans", REGULAR).face));
}
