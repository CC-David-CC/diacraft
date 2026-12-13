//! The expansion of the print fields.

use super::*;

fn labels(sheets: &str, stem: &str, extension: &str) -> Labels {
    Labels {
        settings: PrintHeaderFooter::default(),
        sheets: sheets.to_owned(),
        fields: PrintFields {
            file_stem: stem.to_owned(),
            file_extension: extension.to_owned(),
            short_date: "2026-02-04".to_owned(),
            long_date: "Wednesday, February 4, 2026".to_owned(),
            time: "15:00:00".to_owned(),
            short_time: "15:00".to_owned(),
        },
    }
}

#[test]
fn printed_fields_are_case_sensitive_literal_and_bounded() {
    let labels = labels("7", "Meter", ".diacraft");
    assert_eq!(
        expand("&& &p/&P &n &f&e &d &D &t &T &x &", "3", "Overview", &labels),
        "& 3/7 Overview Meter.diacraft 2026-02-04 Wednesday, February 4, 2026 15:00:00 15:00  "
    );
    assert_eq!(expand(&"&n".repeat(64), "3", &"ç".repeat(128), &labels).chars().count(), MAX_EXPANDED_CHARS);
}

/// (f), as the reference prints the codes on sheet 2 of 3, named Beta, of `r19hf-codes.vsdx`: `&t` is the time with seconds and `&T`
/// hours and minutes; an ampersand and the character after it that no code names print nothing, as does a single ampersand at the end of a text.
#[test]
fn the_codes_print_as_the_reference_prints_them() {
    let labels = labels("3", "r19hf-codes", ".vsdx");
    for (raw, printed) in [
        ("&p", "2"),
        ("&P", "3"),
        ("&n", "Beta"),
        ("&f", "r19hf-codes"),
        ("&e", ".vsdx"),
        ("&f&e", "r19hf-codes.vsdx"),
        ("&&", "&"),
        ("&t", "15:00:00"),
        ("&T", "15:00"),
        ("a&xb", "ab"),
        ("&N&F&E&1", ""),
        ("&\u{e9}!", "!"),
        ("end&", "end"),
        ("&&&", "&"),
    ] {
        assert_eq!(expand(raw, "2", "Beta", &labels), printed, "{raw}");
    }
}
