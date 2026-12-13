//! The characters a shape's text or tip may not hold, checked against the code points the rule names for every character.

use super::unfit_char;

#[kani::proof]
fn a_character_is_refused_exactly_when_it_is_a_control_but_a_line_feed_or_a_tab_or_one_xml_cannot_hold() {
    let c: char = kani::any();
    let named = matches!(u32::from(c), 0x00..=0x08 | 0x0b..=0x1f | 0x7f..=0x9f | 0xfffe | 0xffff);
    assert_eq!(unfit_char(c), named);
    kani::cover!(c == '\t', "a tab");
    kani::cover!(c == '\r', "a carriage return");
    kani::cover!(u32::from(c) == 0x85, "a control of the C1 range");
    kani::cover!(u32::from(c) == 0x2028, "a line separator");
}
