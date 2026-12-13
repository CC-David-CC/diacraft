//! The handwriting face DiaCraft carries: Caveat, the upstream file unchanged, listed with the
//! other faces under its own name; and its place in the search for a face that has a letter the named faces lack, which is the very last.

use diacraft_fonts::synth::SynthFont;
use diacraft_fonts::{FontDb, HANDWRITING_FAMILY, MatchKind};

use crate::{BOLD, REGULAR, bundled, only};

/// The committed file, the upstream one (the xtask test of holds its size and digest).
const UPSTREAM: &[u8] = include_bytes!("../../faces/handwriting/Caveat-Regular.ttf");
/// A currency sign Caveat has (DejaVu Sans has it too bundled that face).
const LIRA: char = '\u{20BA}';
/// A letter Caveat has and the other built-in faces (Ubuntu Light, Hack, DejaVu Sans and DejaVu Sans Bold) lack: Cyrillic capital shha
/// with descender.
const SHHA: char = '\u{0526}';

#[test]
fn the_desktop_database_lists_the_handwriting_face_and_draws_it_by_name() {
    assert_eq!(HANDWRITING_FAMILY, "Caveat");
    let db = bundled();
    assert!(db.families().iter().any(|f| f == HANDWRITING_FAMILY), "{:?}", db.families());
    let found = db.resolve(HANDWRITING_FAMILY, REGULAR);
    assert_eq!((found.kind, found.face.family()), (MatchKind::Named, HANDWRITING_FAMILY));
    assert!(!found.synthetic_bold && !found.synthetic_italic);
    assert_eq!(found.face.data(), UPSTREAM, "the upstream file, unchanged: no subset and no rewrite");
    assert!(found.face.may_embed(), "its OS/2 table allows a PDF to carry a subset");
    // The face has no bold of its own: a bold label is made up, as for every face without one.
    assert!(db.resolve("caveat", BOLD).synthetic_bold);
}

#[test]
fn no_name_that_does_not_ask_for_it_is_drawn_in_it() {
    let db = bundled();
    for name in ["", "0", "Calibri", "Courier New", "Times New Roman", "Zapfino", "Comic Sans MS", "Segoe Script"] {
        assert_ne!(db.resolve(name, REGULAR).face.family(), HANDWRITING_FAMILY, "{name:?}");
    }
}

#[test]
fn a_letter_only_the_handwriting_face_has_is_drawn_by_it_and_not_left_out() {
    let db = bundled();
    assert_eq!(db.covering(&[SHHA]).map(|f| f.family().to_owned()), Some(HANDWRITING_FAMILY.to_owned()));
    // A sign another built-in face has is drawn by that face: DejaVu Sans has the lira sign.
    assert_eq!(db.covering(&[LIRA]).map(|f| f.family().to_owned()), Some("DejaVu Sans".to_owned()));
    // A letter an older built-in face has stays with that face: the handwriting face is never ahead of it.
    assert_ne!(db.covering(&['a']).map(|f| f.family().to_owned()), Some(HANDWRITING_FAMILY.to_owned()));
}

#[test]
fn any_other_face_with_the_letter_comes_before_the_handwriting_face_whatever_it_declares() {
    // The synthetic face declares no script ranges, and Caveat declares the Cyrillic blocks: the ordinary search order would take the
    // face that declares the block first, and a handwritten letter would appear in an ordinary label that another face could draw.
    let mut db = bundled();
    db.add_font_data(SynthFont::new("Silent Shha").chars("\u{0526}", 600).build());
    assert_eq!(db.covering(&[SHHA]).map(|f| f.family().to_owned()), Some("Silent Shha".to_owned()));
    // The diagnostic walk says the same, and looks at the handwriting face last.
    let trace = db.explain_cover(&[SHHA]);
    assert_eq!(trace.chosen.and_then(|i| trace.steps.get(i)).map(|s| s.family.as_str()), Some("Silent Shha"));
    assert_eq!(trace.steps.last().map(|s| s.family.as_str()), Some(HANDWRITING_FAMILY));
    assert_eq!(trace.steps.len(), db.face_count(), "each face is looked at once");
}

#[test]
fn a_handwriting_face_installed_on_the_machine_is_looked_at_last_too() {
    // Two faces of a font folder with the same letter, neither declaring a script range: the folder's order would take the first file.
    let dir = std::env::temp_dir().join(format!("diacraft-fonts-handwriting-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a folder");
    std::fs::write(dir.join("a-script.ttf"), SynthFont::new(HANDWRITING_FAMILY).chars("\u{4E2D}", 500).build()).expect("write");
    std::fs::write(dir.join("b-plain.ttf"), SynthFont::new("Plain Han").chars("\u{4E2D}", 500).build()).expect("write");
    let db = FontDb::with_font_dirs(std::slice::from_ref(&dir));
    let found = db.covering(&['\u{4E2D}']).map(|f| f.family().to_owned());
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(found, Some("Plain Han".to_owned()));
}

#[test]
fn a_handwriting_face_handed_in_at_run_time_is_looked_at_last_too() {
    // The browser fetches the face and hands it in with `add_font_data`, where a caller's face ranks first for its name.
    let db = only(&[SynthFont::new(HANDWRITING_FAMILY).chars("ab", 500), SynthFont::new("Plain").chars("a", 500)]);
    assert_eq!(db.covering(&['a']).map(|f| f.family().to_owned()), Some("Plain".to_owned()));
    assert_eq!(db.covering(&['b']).map(|f| f.family().to_owned()), Some(HANDWRITING_FAMILY.to_owned()), "and drawn where it alone can");
    assert_eq!(db.resolve(HANDWRITING_FAMILY, REGULAR).face.family(), HANDWRITING_FAMILY, "by name it is still found");
    let mut web = FontDb::empty();
    web.add_font_data(SynthFont::new(HANDWRITING_FAMILY).chars("a", 500).build());
    assert!(web.has_family(HANDWRITING_FAMILY));
}
