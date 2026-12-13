//! A system's last-resort face draws an inked place-holder box for a character no other face has. The search for a
//! fallback must never take one for such a character: the box would be drawn as if it were the letter, and the text would not be reported
//! as missing. macOS names its last-resort face `.LastResort`; older versions named it `LastResort`.

use diacraft_fonts::synth::SynthFont;
use diacraft_fonts::{Cover, FontDb};

use crate::REGULAR;
use crate::boundaries::Dir;

/// A character no bundled face but DejaVu Sans draws (it draws it as an outline).
const EMOJI: &str = "\u{1F600}";

/// The two names macOS has given its last-resort face.
const NAMES: [&str; 2] = [".LastResort", "LastResort"];

/// A face for the emoji that declares OS/2 ranges, as a real last-resort face (which covers every block) and DejaVu Sans do: the search
/// looks at every such face before one that declares nothing.
fn emoji_face(name: &str, advance: u16) -> SynthFont {
    let mut font = SynthFont::new(name).chars(EMOJI, advance);
    font.unicode_ranges = [1, 0, 0, 0];
    font
}

#[test]
fn a_system_last_resort_face_is_never_the_fallback_for_a_missing_character() {
    for (n, name) in NAMES.into_iter().enumerate() {
        // The last-resort face is the first file of the folder, so the search looks at it first; its glyph is an inked box, so the
        // search's own test (`Face::draws`) would take it. The face after it has the character too.
        let d = Dir::new(&format!("lastresort{n}"));
        let last = emoji_face(name, 600).build();
        d.write("a-last-resort.ttf", &last);
        d.write("b-has-emoji.ttf", &emoji_face("Has Emoji", 700).build());
        let db = d.db();
        assert!(db.pick(name, REGULAR).draws('\u{1F600}'), "{name}: the fake glyph is an inked box, the trap this test is for");
        assert_eq!(db.covering(&['\u{1F600}']).map(|f| f.family().to_owned()).as_deref(), Some("Has Emoji"), "{name}: the next face that has it");
        // The diagnostic walk is the search's own order, so it never looks at the last-resort face either.
        let trace = db.explain_cover(&['\u{1F600}']);
        assert!(!trace.steps.iter().any(|step| step.family == name), "{name}: not looked at, not even in the trace");
        assert_eq!(
            trace.chosen.and_then(|i| trace.steps.get(i)).map(|step| step.family.as_str()),
            Some("Has Emoji"),
            "{name}: the trace chooses the face the search does"
        );
        // With no other face at all, the character is one no face draws, not a box from the last-resort face.
        let mut alone = FontDb::empty();
        assert_eq!(alone.add_font_data(last).added, 1, "{name}");
        assert!(matches!(alone.covering_checked(&['\u{1F600}']), Cover::Missing), "{name}: nothing draws it");
    }
}

#[test]
fn the_bundled_dejavu_sans_draws_the_emoji_when_no_system_face_does() {
    // The order of the bundled faces after the machine's: Ubuntu Light, Hack, DejaVu Sans Regular, DejaVu Sans Bold, then Caveat. DejaVu
    // Sans Regular draws the emoji as an outline, so it is the answer with no system face that has it.
    let db = crate::bundled();
    assert_eq!(db.covering(&['\u{1F600}']).map(|f| f.family().to_owned()).as_deref(), Some("DejaVu Sans"));
}
