//! Kani proof harnesses for the characters a document property's text may hold ([`super::refused_char`]).

use super::refused_char;

/// For every character: one the properties take is a character of XML 1.0 (`Char`: a tab, a line feed, a carriage return, U+0020 to U+D7FF, U+E000 to U+FFFD, U+10000 and
/// up), so every format the properties are written to can hold it; and the tab, the line feed and the carriage return are taken.
#[kani::proof]
fn a_character_the_properties_take_is_one_xml_holds() {
    let c: char = kani::any();
    let xml = matches!(c, '\t' | '\n' | '\r' | '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}');
    if !refused_char(c) {
        assert!(xml);
    }
    if matches!(c, '\t' | '\n' | '\r') {
        assert!(!refused_char(c));
    }
}
