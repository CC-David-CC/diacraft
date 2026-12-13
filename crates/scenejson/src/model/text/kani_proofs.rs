//! The characters a text keeps: those a drawing file can hold.
use super::*;

/// `kept`, which `sanitize` maps over each character of a text, for **every** character: it keeps tab, line feed, carriage return and every
/// character from the space up but U+FFFE and U+FFFF, and gives U+FFFD in place of each other one.
#[kani::proof]
fn a_kept_character_is_the_character_a_file_can_hold_or_the_replacement_mark() {
    let c: char = kani::any();
    let holdable = matches!(c, '\t' | '\n' | '\r') || (c >= ' ' && c != '\u{fffe}' && c != '\u{ffff}');
    let k = kept(c);
    assert!(k == if holdable { c } else { '\u{fffd}' });
    // What is kept is always a character a file can hold.
    assert!(matches!(k, '\t' | '\n' | '\r') || (k >= ' ' && k != '\u{fffe}' && k != '\u{ffff}'));
    kani::cover!(k != c, "a character replaced");
    kani::cover!(k == c && c > '\u{7f}', "a character past ASCII kept");
}
