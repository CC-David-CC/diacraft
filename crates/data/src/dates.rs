//! Dates in a table: which number formats of a workbook show a date and what date a serial number stands for, and the ISO 8601 forms a text file writes.
//! Every date is worked out by `jiff`.

use jiff::SignedDuration;
use jiff::civil::{DateTime, date};

/// The built-in number formats (ECMA-376 Part 1 §18.8.30) that show a date: 14 to 17 (`mm-dd-yy` to `mmm-yy`) and 22 (`m/d/yy h:mm`). 18 to 21 and 45 to 47 are times of day
/// or durations and are read as numbers.
pub(crate) fn builtin_is_date(id: u32) -> bool {
    matches!(id, 14..=17 | 22)
}

/// Whether a format code shows a date: it holds a `y`, a `d`, or an `m` that is a month, outside quoted text, brackets and escaped characters. An `m` of one or two letters is a
/// minute when an hour comes before it (`h:mm`, `[h]:mm`) or a second after it (`mm:ss`).
pub(crate) fn code_is_date(code: &str) -> bool {
    let bytes = code.as_bytes();
    let mut at = 0;
    let mut after_hour = false;
    // An `m` that no hour came before: it is a month unless a second follows.
    let mut month = false;
    while let Some(&byte) = bytes.get(at) {
        let rest = bytes.get(at..).unwrap_or_default();
        let starts = |word: &[u8]| rest.get(..word.len()).is_some_and(|head| head.eq_ignore_ascii_case(word));
        let mut step = 1;
        match byte.to_ascii_lowercase() {
            b'"' => step = closing(rest, b'"'),
            // The next character is literal text, the width of a space, or the one that fills the column.
            b'\\' | b'_' | b'*' => step = 2,
            b'[' => {
                step = closing(rest, b']');
                // `[h]` is an elapsed hour and counts as one; a colour or a locale (`[Red]`, `[$-409]`) says nothing.
                let inside = rest.get(1..step.saturating_sub(1)).unwrap_or_default();
                if !inside.is_empty() && inside.iter().all(|b| b.eq_ignore_ascii_case(&b'h')) {
                    after_hour = true;
                }
            }
            // The `M` of a twelve-hour clock is neither a month nor a minute.
            b'a' if starts(b"am/pm") => step = 5,
            b'a' if starts(b"a/p") => step = 3,
            b'y' | b'd' => return true,
            b'h' => {
                if month {
                    return true;
                }
                after_hour = true;
            }
            b's' => {
                month = false;
                after_hour = false;
            }
            b'm' => {
                step = rest.iter().take_while(|b| b.eq_ignore_ascii_case(&b'm')).count();
                // Three or more letters name the month.
                if month || step > 2 {
                    return true;
                }
                month = !after_hour;
                after_hour = false;
            }
            _ => {}
        }
        at = at.saturating_add(step.max(1));
    }
    month
}

/// The length of the run of `rest` up to and including the next `end` after its first byte, or all of it.
fn closing(rest: &[u8], end: u8) -> usize {
    rest.iter().skip(1).position(|&b| b == end).map_or(rest.len(), |i| i + 2)
}

/// The date a serial number of a workbook stands for, to the second: days from 1899-12-30 (the 1900 date system) or from 1904-01-01, the fraction the time of day. `None` for a
/// number outside 0001-01-01 to 9999-12-31, which is then read as the number.
pub(crate) fn serial_date(serial: f64, from_1904: bool) -> Option<String> {
    // Far past either end of the calendar, and small enough that the seconds are exact. A NaN is outside every range.
    if !(-4_000_000.0..=4_000_000.0).contains(&serial) {
        return None;
    }
    let base = if from_1904 { date(1904, 1, 1) } else { date(1899, 12, 30) };
    let seconds = (serial * 86_400.0).round() as i64;
    let when = base.at(0, 0, 0, 0).checked_add(SignedDuration::from_secs(seconds)).ok()?;
    (when.year() >= 1).then(|| iso(when))
}

/// A date and time as a data set keeps it: `YYYY-MM-DDThh:mm:ss`.
pub(crate) fn iso(when: DateTime) -> String {
    format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}", when.year(), when.month(), when.day(), when.hour(), when.minute(), when.second())
}

/// `YYYY-MM-DD` or `YYYY-MM-DDThh:mm[:ss]`, a day and a time the calendar has: the forms a text file writes a date in.
pub(crate) fn iso_date(text: &str) -> Option<DateTime> {
    let form: &[u8] = match text.len() {
        10 => b"0000-00-00",
        16 => b"0000-00-00T00:00",
        19 => b"0000-00-00T00:00:00",
        _ => return None,
    };
    if !text.bytes().zip(form).all(|(byte, &want)| if want == b'0' { byte.is_ascii_digit() } else { byte == want }) {
        return None;
    }
    let number = |from: usize, to: usize| text.get(from..to).map_or(Some(0), |s| s.parse::<i16>().ok());
    let part = |from: usize| number(from, from + 2).and_then(|n| i8::try_from(n).ok());
    let year = number(0, 4).filter(|y| *y >= 1)?;
    DateTime::new(year, part(5)?, part(8)?, part(11)?, part(14)?, part(17)?, 0).ok()
}

/// The date of a workbook's `d` cell: an ISO 8601 form, whose fraction of a second and `Z` are dropped.
pub(crate) fn stored_date(text: &str) -> Option<DateTime> {
    let text = text.trim();
    let text = text.strip_suffix('Z').unwrap_or(text);
    let whole = match text.split_once('.') {
        Some((whole, fraction)) if whole.len() == 19 && fraction.bytes().all(|b| b.is_ascii_digit()) => whole,
        _ => text,
    };
    iso_date(whole)
}

#[cfg(kani)]
mod kani_proofs {
    //! How a table's number formats are read on short inputs: the end of a quoted or bracketed run, and whether a format
    //! shows a date.
    //!
    //! **Not proved here** (the unit tests hold them): format codes past six ASCII characters; the ISO forms a text file writes (`iso_date`), whose harnesses ran
    //! out of memory or past 900 s even with two free digits and the rest of the text fixed, and even with jiff's `DateTime::new` replaced by any answer; and a workbook's
    //! serial number (`serial_date`), whose sum of seconds in jiff ran past 600 s on a free number.
    use super::*;

    /// `closing` for **every** run of up to eight bytes and every end byte: the length up to and including the first `end` after the first byte, or the whole run; so a step
    /// of `code_is_date` is never 0 on a run that holds anything, and never passes its end.
    #[kani::proof]
    #[kani::unwind(10)]
    fn a_quoted_or_bracketed_run_ends_at_its_first_closing_byte_after_the_first_or_at_the_end() {
        let bytes: [u8; 8] = kani::any();
        let len: usize = kani::any();
        kani::assume(len <= 8);
        let end: u8 = kani::any();
        let rest = &bytes[..len];
        let n = closing(rest, end);
        if len == 0 {
            assert!(n == 0);
            return;
        }
        assert!(1 <= n && n <= len);
        match (1..len).find(|&i| rest[i] == end) {
            Some(i) => {
                assert!(n == i + 1 && rest[n - 1] == end);
            }
            None => {
                assert!(n == len);
            }
        }
        // `&` reads both sides, so the covers read `bytes`, which is never shorter than eight.
        kani::cover!((len == 8) & (n == 2), "closed by the second byte");
        kani::cover!((len == 8) & (n == 8) & (bytes[7] != end), "never closed");
        kani::cover!((len > 1) & (bytes[0] == end) & (n == len), "the first byte is not the closing one");
    }

    macro_rules! date_code_harnesses {
        ($($name:ident: $n:literal),* $(,)?) => {
            $(
                /// `code_is_date` for **every** ASCII number format of this many characters: it ends, and never panics; a format with no `y`, `d` or `m` shows no date; one
                /// that starts with `y` or `d`, or with three `m`s, shows one; and one that is all quoted text shows none.
                #[kani::proof]
                #[kani::unwind(9)]
                fn $name() {
                    let bytes: [u8; $n] = kani::any();
                    kani::assume(bytes.is_ascii());
                    let Ok(code) = String::from_utf8(bytes.to_vec()) else { return };
                    let date = code_is_date(&code);
                    let has = |letter: u8| bytes.iter().any(|b| b.to_ascii_lowercase() == letter);
                    if !has(b'y') && !has(b'd') && !has(b'm') {
                        assert!(!date);
                    }
                    let first = bytes[0].to_ascii_lowercase();
                    if first == b'y' || first == b'd' {
                        assert!(date);
                    }
                    if bytes[..3].iter().all(|b| b.to_ascii_lowercase() == b'm') {
                        assert!(date);
                    }
                    if bytes[0] == b'"' && bytes[$n - 1] == b'"' && !(1..$n - 1).any(|i| bytes[i] == b'"') {
                        assert!(!date);
                    }
                    kani::cover!(date & !has(b'y') & !has(b'd'), "a month and nothing else");
                    kani::cover!(!date & has(b'm'), "an m that is a minute");
                    kani::cover!(!date & has(b'y'), "a y in quotes or brackets");
                }
            )*
        };
    }

    date_code_harnesses! {
        a_number_format_of_five_characters_shows_a_date_by_its_y_d_and_month_m: 5,
        a_number_format_of_six_characters_shows_a_date_by_its_y_d_and_month_m: 6,
    }
}
