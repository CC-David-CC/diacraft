//! Write delimited text: the one CSV writer of the workspace, beside the
//! reader (`delimited.rs`). Shape reports and Compare's Save Results write through it.
//!
//! **The file's form.** UTF-8 that begins with the byte order mark `EF BB BF`, so that a spreadsheet opens it as UTF-8 in any locale. Every record, the last
//! one too, ends in CR LF. The first record the caller gives is the header; every record has as many fields as the first (RFC 4180, section 2). The
//! separator is a comma, a semicolon or a tab ([`Separator`]).
//!
//! **Quoting.** A field is enclosed in double quotes when it holds the separator, a double quote, a CR or an LF, or begins or ends with a blank (a
//! character that is white space); a double quote inside is written twice. Any other field is written bare, and an empty field is empty.
//!
//! **A field a spreadsheet would run.** A field whose first character, after any blanks, is `=`, `+`, `-`, `@` or one of their full-width forms (U+FF1D,
//! U+FF0B, U+FF0D, U+FF20), and which is not a plain number (an optional sign, digits with at most one decimal point, an optional exponent, as a whole),
//! gets a single quote `'` before it, as does a field that begins with a tab, a CR or an LF ([`Written::guarded`] counts them). A plain number such as `-5`
//! or `+3.25` is written as it is.
//!
//! **A cell is cut at [`MAX_FIELD_CHARS`] characters** (the most a spreadsheet's cell holds), the guard's quote counted: a longer field ends in an
//! ellipsis (`…`) and is counted in [`Written::cut`]. A NUL cannot be read back by this crate's reader and is written as a blank.
//!
//! **The byte cap is the caller's**: a record that would take the file past it is refused with [`Error::Limit`] and leaves the writer as it was, so a
//! caller can stop there and keep the records before it, and [`write_table`] gives no bytes at all.

use std::borrow::Cow;

use crate::{Error, MAX_COLUMNS};

/// The most characters a field keeps: the most a cell of a spreadsheet holds.
pub const MAX_FIELD_CHARS: usize = 32_767;

/// The byte order mark that begins a file.
pub const BYTE_ORDER_MARK: [u8; 3] = [0xEF, 0xBB, 0xBF];

/// The mark that closes a field cut at [`MAX_FIELD_CHARS`].
pub const ELLIPSIS: char = '\u{2026}';

/// What separates the fields of a record.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Separator {
    /// `,`, the default.
    #[default]
    Comma,
    /// `;`, which a spreadsheet whose decimal separator is a comma reads.
    Semicolon,
    /// A tab.
    Tab,
}

impl Separator {
    /// The three, in the order a list shows them.
    pub const ALL: [Separator; 3] = [Separator::Comma, Separator::Semicolon, Separator::Tab];

    /// The character that is written between two fields.
    pub fn character(self) -> char {
        match self {
            Separator::Comma => ',',
            Separator::Semicolon => ';',
            Separator::Tab => '\t',
        }
    }

    /// The word a command or a list names it by: `comma`, `semicolon` or `tab`.
    pub fn word(self) -> &'static str {
        match self {
            Separator::Comma => "comma",
            Separator::Semicolon => "semicolon",
            Separator::Tab => "tab",
        }
    }

    /// The separator `word` names, in any letter case; `None` for any other word.
    pub fn from_word(word: &str) -> Option<Separator> {
        Separator::ALL.into_iter().find(|s| s.word().eq_ignore_ascii_case(word.trim()))
    }
}

/// What a writer made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Written {
    /// The file: the byte order mark and every record, each ended by CR LF.
    pub bytes: Vec<u8>,
    /// The records written, the header included.
    pub records: usize,
    /// How many fields got a quote before them because a spreadsheet would run them.
    pub guarded: usize,
    /// How many fields were cut at [`MAX_FIELD_CHARS`].
    pub cut: usize,
}

/// A writer of delimited text that holds the file in memory, one record at a time, and never past its byte cap.
#[derive(Debug)]
pub struct Writer {
    out: Vec<u8>,
    separator: Separator,
    cap: usize,
    width: Option<usize>,
    records: usize,
    guarded: usize,
    cut: usize,
}

impl Writer {
    /// A writer with only the byte order mark written. `cap` is the most bytes the file may have; a cap too small for the mark is [`Error::Limit`].
    pub fn new(separator: Separator, cap: usize) -> Result<Writer, Error> {
        if cap < BYTE_ORDER_MARK.len() {
            return Err(Error::Limit("file bytes"));
        }
        Ok(Writer { out: BYTE_ORDER_MARK.to_vec(), separator, cap, width: None, records: 0, guarded: 0, cut: 0 })
    }

    /// The bytes held so far, the byte order mark included.
    pub fn byte_len(&self) -> usize {
        self.out.len()
    }

    /// The records written so far, the header included.
    pub fn records(&self) -> usize {
        self.records
    }

    /// Writes one record (the first is the header). A record of another width than the first, or of more than [`MAX_COLUMNS`] fields, is [`Error::Invalid`]
    /// or [`Error::Limit`]; one that would take the file past the cap is [`Error::Limit`] (`file bytes`). **A record that is refused changes nothing.**
    pub fn record<S: AsRef<str>>(&mut self, fields: &[S]) -> Result<(), Error> {
        if fields.is_empty() {
            return Err(Error::Invalid("a record has no fields"));
        }
        if fields.len() > MAX_COLUMNS {
            return Err(Error::Limit("columns"));
        }
        if self.width.is_some_and(|w| w != fields.len()) {
            return Err(Error::Invalid("a record has another number of fields than the header"));
        }
        let (start, guarded, cut) = (self.out.len(), self.guarded, self.cut);
        let written = self.fields_of(fields);
        if written.is_err() {
            self.out.truncate(start);
            self.guarded = guarded;
            self.cut = cut;
            return written;
        }
        self.width = Some(fields.len());
        self.records = self.records.saturating_add(1);
        Ok(())
    }

    fn fields_of<S: AsRef<str>>(&mut self, fields: &[S]) -> Result<(), Error> {
        let separator = self.separator.character();
        for (i, field) in fields.iter().enumerate() {
            if i > 0 {
                self.push_char(separator);
            }
            let made = field_text(field.as_ref());
            self.guarded = self.guarded.saturating_add(usize::from(made.guarded));
            self.cut = self.cut.saturating_add(usize::from(made.cut));
            if fields.len() == 1 && made.text.is_empty() {
                // The reader skips a line with nothing on it, so a record's only field is written as two quotes when empty, to read back.
                self.out.extend_from_slice(b"\"\"");
            } else {
                self.push_field(&made.text, separator);
            }
            self.within_cap()?;
        }
        self.out.extend_from_slice(b"\r\n");
        self.within_cap()
    }

    fn within_cap(&self) -> Result<(), Error> {
        if self.out.len() > self.cap { Err(Error::Limit("file bytes")) } else { Ok(()) }
    }

    fn push_char(&mut self, c: char) {
        let mut buf = [0_u8; 4];
        self.out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
    }

    fn push_field(&mut self, text: &str, separator: char) {
        if !needs_quotes(text, separator) {
            self.out.extend_from_slice(text.as_bytes());
            return;
        }
        self.out.push(b'"');
        for c in text.chars() {
            if c == '"' {
                self.out.push(b'"');
            }
            self.push_char(c);
        }
        self.out.push(b'"');
    }

    /// The file and its counts.
    pub fn finish(self) -> Written {
        Written { bytes: self.out, records: self.records, guarded: self.guarded, cut: self.cut }
    }
}

/// Writes `header` and then `rows` as one file with the byte cap `cap`: the whole file, or [`Error::Limit`] and no bytes when it would be longer (a
/// record of another width than the header is [`Error::Invalid`]).
pub fn write_table<H: AsRef<str>, F: AsRef<str>>(header: &[H], rows: &[Vec<F>], separator: Separator, cap: usize) -> Result<Written, Error> {
    let mut writer = Writer::new(separator, cap)?;
    writer.record(header)?;
    for row in rows {
        writer.record(row)?;
    }
    Ok(writer.finish())
}

/// One field as it is written, before the quotes that enclose it.
struct Made {
    text: String,
    guarded: bool,
    cut: bool,
}

/// `raw` with a NUL made a blank, the guard's quote in front when a spreadsheet would run it, and at most [`MAX_FIELD_CHARS`] characters.
fn field_text(raw: &str) -> Made {
    let raw: Cow<'_, str> = if raw.contains('\0') { Cow::Owned(raw.replace('\0', " ")) } else { Cow::Borrowed(raw) };
    let guarded = would_run(&raw);
    let mut text = String::new();
    if guarded {
        text.push('\'');
    }
    let room = MAX_FIELD_CHARS.saturating_sub(text.chars().count());
    let mut chars = raw.chars();
    text.extend(chars.by_ref().take(room));
    let cut = chars.next().is_some();
    if cut {
        // The last kept character gives way to the ellipsis, so the field is exactly the cap.
        text.pop();
        text.push(ELLIPSIS);
    }
    Made { text, guarded, cut }
}

/// Whether a spreadsheet may read `text` as a formula: it begins with a tab, a CR or an LF, or its first character after any blanks is one of the
/// characters that start a formula and what follows is not a plain number.
fn would_run(text: &str) -> bool {
    if text.starts_with(['\t', '\r', '\n']) {
        return true;
    }
    let rest = text.trim_start_matches(char::is_whitespace);
    matches!(rest.chars().next(), Some('=' | '+' | '-' | '@' | '\u{ff1d}' | '\u{ff0b}' | '\u{ff0d}' | '\u{ff20}')) && !is_plain_number(rest)
}

/// Whether `text` as a whole is an optional sign, digits with at most one decimal point (digits on at least one side of it), and an optional exponent.
fn is_plain_number(text: &str) -> bool {
    let bytes = text.as_bytes();
    let mut at = usize::from(matches!(bytes.first(), Some(b'+' | b'-')));
    let whole = digits_from(bytes, at);
    at = at.saturating_add(whole);
    let mut fraction = 0;
    if bytes.get(at) == Some(&b'.') {
        at = at.saturating_add(1);
        fraction = digits_from(bytes, at);
        at = at.saturating_add(fraction);
    }
    if whole == 0 && fraction == 0 {
        return false;
    }
    if matches!(bytes.get(at), Some(b'e' | b'E')) {
        at = at.saturating_add(1);
        at = at.saturating_add(usize::from(matches!(bytes.get(at), Some(b'+' | b'-'))));
        let exponent = digits_from(bytes, at);
        if exponent == 0 {
            return false;
        }
        at = at.saturating_add(exponent);
    }
    at == bytes.len()
}

/// How many ASCII digits `bytes` has in a row from `at`.
fn digits_from(bytes: &[u8], at: usize) -> usize {
    bytes.get(at..).map_or(0, |rest| rest.iter().take_while(|b| b.is_ascii_digit()).count())
}

/// Whether a field must be enclosed in double quotes: it holds the separator, a double quote, a CR or an LF, or begins or ends with a blank.
fn needs_quotes(text: &str, separator: char) -> bool {
    text.chars().any(|c| c == separator || c == '"' || c == '\r' || c == '\n')
        || text.chars().next().is_some_and(char::is_whitespace)
        || text.chars().next_back().is_some_and(char::is_whitespace)
}

#[cfg(kani)]
mod kani_proofs {
    //! The guard of the CSV writer on short texts.
    //!
    //! **Not proved here:** texts with characters past ASCII (a blank there is Unicode's, and so are the four full-width formula signs), and longer texts. The unit tests
    //! hold them.
    use super::*;

    /// A blank as `char::is_whitespace` reads an ASCII character.
    fn blank(b: u8) -> bool {
        matches!(b, b' ' | b'\t' | b'\n' | 0x0B | 0x0C | b'\r')
    }

    macro_rules! guard_harnesses {
        ($($name:ident: $n:literal),* $(,)?) => {
            $(
                /// `would_run` for **every** ASCII text of this many characters: guarded exactly when it starts with a tab, a CR or an LF, or its first character that is
                /// not a blank is `=`, `+`, `-` or `@` and what follows the blanks is no plain number; so a plain number is never guarded.
                #[kani::proof]
                #[kani::unwind(9)]
                fn $name() {
                    let bytes: [u8; $n] = kani::any();
                    kani::assume(bytes.is_ascii());
                    let Ok(text) = String::from_utf8(bytes.to_vec()) else { return };
                    let guarded = would_run(&text);
                    let first = bytes.iter().position(|&b| !blank(b));
                    let starts_a_line = matches!(bytes[0], b'\t' | b'\r' | b'\n');
                    let formula = first.is_some_and(|i| matches!(bytes[i], b'=' | b'+' | b'-' | b'@'));
                    let plain = first.is_some_and(|i| is_plain_number(&text[i..]));
                    assert!(guarded == (starts_a_line || (formula && !plain)));
                    if is_plain_number(&text) {
                        assert!(!guarded);
                    }
                    kani::cover!(guarded & !starts_a_line, "a formula");
                    kani::cover!(!guarded & formula, "a signed number");
                    kani::cover!(guarded & starts_a_line, "a tab, CR or LF first");
                }
            )*
        };
    }

    guard_harnesses! {
        a_cell_of_four_characters_is_guarded_exactly_when_it_would_run_as_a_formula: 4,
        a_cell_of_six_characters_is_guarded_exactly_when_it_would_run_as_a_formula: 6,
    }

    /// `is_plain_number` for **every** text of six bytes: never a panic, and a plain number holds a digit and nothing but digits, signs, a point and `e` or `E`, with a
    /// sign only first or after the `e`.
    #[kani::proof]
    #[kani::unwind(9)]
    fn a_plain_number_is_digits_with_a_sign_a_point_and_an_exponent_at_most() {
        let bytes: [u8; 6] = kani::any();
        let Ok(text) = String::from_utf8(bytes.to_vec()) else { return };
        if is_plain_number(&text) {
            assert!(bytes.iter().any(u8::is_ascii_digit));
            assert!(bytes.iter().all(|b| b.is_ascii_digit() || matches!(b, b'+' | b'-' | b'.' | b'e' | b'E')));
            assert!(bytes.iter().filter(|&&b| b == b'.').count() <= 1);
            assert!((1..bytes.len()).all(|i| !matches!(bytes[i], b'+' | b'-') || matches!(bytes[i - 1], b'e' | b'E')));
            kani::cover!(bytes.contains(&b'e'), "an exponent");
        }
        kani::cover!(!is_plain_number(&text) & bytes.iter().all(|b| b.is_ascii_digit() || *b == b'.'), "two points");
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use crate::delimited;

    fn file(rows: &[&[&str]], separator: Separator) -> String {
        let mut writer = Writer::new(separator, 1 << 20).unwrap();
        for row in rows {
            writer.record(row).unwrap();
        }
        String::from_utf8(writer.finish().bytes).unwrap()
    }

    fn bom(text: &str) -> String {
        format!("\u{feff}{text}")
    }

    #[test]
    fn a_file_begins_with_the_byte_order_mark_and_every_record_ends_in_crlf() {
        let written = write_table(&["A", "B"], &[vec!["1", "2"], vec!["3", "4"]], Separator::Comma, 1 << 20).unwrap();
        assert_eq!(written.bytes, b"\xEF\xBB\xBFA,B\r\n1,2\r\n3,4\r\n");
        assert_eq!((written.records, written.guarded, written.cut), (3, 0, 0));
        let empty = Writer::new(Separator::Comma, 10).unwrap();
        assert_eq!((empty.records(), empty.byte_len()), (0, 3));
        assert_eq!(empty.finish().bytes, BYTE_ORDER_MARK);
    }

    #[test]
    fn a_field_is_quoted_for_the_separator_a_quote_a_line_break_or_a_blank_at_either_end() {
        let rows: &[&[&str]] = &[&["Desk, oak", "Ana's \"big\" desk", "a\nb", "a\r\nb", " Lamp", "Lamp ", "", "plain", "semi;colon", "tab\tin"]];
        assert_eq!(
            file(rows, Separator::Comma),
            bom("\"Desk, oak\",\"Ana's \"\"big\"\" desk\",\"a\nb\",\"a\r\nb\",\" Lamp\",\"Lamp \",,plain,semi;colon,tab\tin\r\n")
        );
    }

    #[test]
    fn the_separator_decides_which_fields_need_quotes() {
        let rows: &[&[&str]] = &[&["Desk, oak", "Ana's \"big\" desk", "", "A-1", "x;y", "t\tt"]];
        assert_eq!(file(rows, Separator::Semicolon), bom("Desk, oak;\"Ana's \"\"big\"\" desk\";;A-1;\"x;y\";t\tt\r\n"));
        assert_eq!(file(rows, Separator::Tab), bom("Desk, oak\t\"Ana's \"\"big\"\" desk\"\t\tA-1\tx;y\t\"t\tt\"\r\n"));
    }

    #[test]
    fn a_field_a_spreadsheet_would_run_gets_a_quote_before_it_and_is_counted() {
        let rows: &[&[&str]] =
            &[&["=1+2", "+SUM(A1)", "-1+2", "@cmd", "\u{ff1d}1", "\u{ff0b}1", "\u{ff0d}1", "\u{ff20}x", "=a,b", "-", "+", "'=kept"]];
        let mut writer = Writer::new(Separator::Comma, 1 << 20).unwrap();
        writer.record(rows[0]).unwrap();
        let written = writer.finish();
        let text = String::from_utf8(written.bytes).unwrap();
        assert_eq!(text, bom("'=1+2,'+SUM(A1),'-1+2,'@cmd,'\u{ff1d}1,'\u{ff0b}1,'\u{ff0d}1,'\u{ff20}x,\"'=a,b\",'-,'+,'=kept\r\n"));
        assert_eq!(written.guarded, 11, "eleven fields were marked: the last is only a field that begins with a quote");
    }

    #[test]
    fn a_field_that_begins_with_a_tab_a_line_break_or_blanks_before_a_formula_is_guarded_too() {
        let rows: &[&[&str]] = &[&["\t1", "\r2", "\nx", " =1+2", "\u{a0}@x", "\t -5+1", " -5", "  +3.25", "x =1", "\u{3000}\u{ff1d}1", " "]];
        let mut writer = Writer::new(Separator::Comma, 1 << 20).unwrap();
        writer.record(rows[0]).unwrap();
        let written = writer.finish();
        let text = String::from_utf8(written.bytes).unwrap();
        assert_eq!(text, bom("'\t1,\"'\r2\",\"'\nx\",' =1+2,'\u{a0}@x,'\t -5+1,\" -5\",\"  +3.25\",x =1,'\u{3000}\u{ff1d}1,\" \"\r\n"));
        assert_eq!(written.guarded, 7, "a plain number after blanks and a formula start after other text are not marked");
    }

    #[test]
    fn a_plain_number_is_written_as_it_is() {
        let numbers = ["-5", "+3.25", "-0.5", "+.5", "-5.", "-1e3", "+2.5E-4", "-12E+7", "5"];
        let notes = ["-", "+.", "-.e1", "-1e", "-1e+", "-1.2.3", "-5 ", "-5a", "- 5", "+-5", "-5e3.1", "--5", "-１"];
        let row: Vec<&str> = numbers.iter().chain(notes.iter()).copied().collect();
        let mut writer = Writer::new(Separator::Semicolon, 1 << 20).unwrap();
        writer.record(&row).unwrap();
        let written = writer.finish();
        let text = String::from_utf8(written.bytes).unwrap();
        let parts: Vec<&str> = text.trim_start_matches('\u{feff}').trim_end().split(';').collect();
        assert_eq!(&parts[..numbers.len()], &numbers, "no number is marked");
        for (made, note) in parts[numbers.len()..].iter().zip(notes) {
            assert_eq!(made.trim_matches('"'), format!("'{note}"), "{note:?} is no plain number");
        }
        assert_eq!(written.guarded, notes.len());
    }

    #[test]
    fn a_field_past_the_cap_ends_in_an_ellipsis_and_is_counted() {
        let long = "x".repeat(40_000);
        let exact = "y".repeat(MAX_FIELD_CHARS);
        let short = "z".repeat(200);
        let mut writer = Writer::new(Separator::Comma, 1 << 20).unwrap();
        writer.record(&[long.as_str(), exact.as_str(), short.as_str()]).unwrap();
        let written = writer.finish();
        let text = String::from_utf8(written.bytes).unwrap();
        let fields: Vec<&str> = text.trim_start_matches('\u{feff}').trim_end().split(',').collect();
        assert_eq!(fields[0].chars().count(), MAX_FIELD_CHARS);
        assert!(fields[0].ends_with(ELLIPSIS) && fields[0].starts_with("xxx"));
        assert_eq!(fields[1], exact, "a field of the cap's length is whole");
        assert_eq!(fields[2], short);
        assert_eq!(written.cut, 1);
    }

    #[test]
    fn the_guards_quote_counts_toward_the_cap() {
        let formula = format!("={}", "a".repeat(MAX_FIELD_CHARS));
        let mut writer = Writer::new(Separator::Comma, 1 << 20).unwrap();
        writer.record(&[formula.as_str()]).unwrap();
        let written = writer.finish();
        let text = String::from_utf8(written.bytes).unwrap();
        let field = text.trim_start_matches('\u{feff}').trim_end();
        assert_eq!(field.chars().count(), MAX_FIELD_CHARS);
        assert!(field.starts_with("'=a") && field.ends_with(ELLIPSIS));
        assert_eq!((written.guarded, written.cut), (1, 1));
    }

    #[test]
    fn a_record_past_the_byte_cap_is_refused_and_changes_nothing() {
        let mut writer = Writer::new(Separator::Comma, 3 + 5 + 7).unwrap();
        writer.record(&["a", "b"]).unwrap();
        let before = writer.byte_len();
        assert!(matches!(writer.record(&["=bad", "a long field"]), Err(Error::Limit("file bytes"))));
        assert_eq!((writer.byte_len(), writer.records()), (before, 1));
        writer.record(&["c", "d"]).unwrap();
        let written = writer.finish();
        assert_eq!(written.bytes, b"\xEF\xBB\xBFa,b\r\nc,d\r\n");
        assert_eq!((written.guarded, written.cut), (0, 0), "a refused record counts nothing");
        assert!(matches!(write_table(&["a"], &[vec!["bb"]], Separator::Comma, 3 + 3 + 4 - 1), Err(Error::Limit("file bytes"))));
        assert!(write_table(&["a"], &[vec!["bb"]], Separator::Comma, 3 + 3 + 4).is_ok());
        assert!(matches!(Writer::new(Separator::Comma, 2), Err(Error::Limit("file bytes"))));
    }

    #[test]
    fn records_have_the_header_s_width() {
        let mut writer = Writer::new(Separator::Comma, 1 << 20).unwrap();
        assert!(matches!(writer.record::<&str>(&[]), Err(Error::Invalid(_))));
        writer.record(&["a", "b"]).unwrap();
        assert!(matches!(writer.record(&["only"]), Err(Error::Invalid(_))));
        assert!(matches!(writer.record(&["1", "2", "3"]), Err(Error::Invalid(_))));
        assert_eq!(writer.records(), 1);
        let wide = vec!["x"; MAX_COLUMNS + 1];
        assert!(matches!(Writer::new(Separator::Comma, 1 << 20).unwrap().record(&wide), Err(Error::Limit("columns"))));
    }

    #[test]
    fn a_nul_is_written_as_a_blank() {
        assert_eq!(file(&[&["a\0b", "\0"]], Separator::Comma), bom("a b,\" \"\r\n"));
    }

    #[test]
    fn separators_have_words_and_characters() {
        assert_eq!(Separator::default(), Separator::Comma);
        assert_eq!(Separator::ALL.map(Separator::character), [',', ';', '\t']);
        assert_eq!(Separator::ALL.map(Separator::word), ["comma", "semicolon", "tab"]);
        assert_eq!(Separator::from_word("Semicolon"), Some(Separator::Semicolon));
        assert_eq!(Separator::from_word(" TAB "), Some(Separator::Tab));
        assert_eq!(Separator::from_word("pipe"), None);
        assert_eq!(Separator::from_word(""), None);
    }

    /// What a record reads back as by this crate's reader with the separator `separator`.
    fn read_back(bytes: &[u8], separator: Separator) -> Vec<Vec<String>> {
        let (text, _) = crate::encoding::decode(bytes, None).unwrap();
        let rows = delimited::read(&text, separator.character()).unwrap();
        rows.iter().map(|r| r.iter().map(|c| c.display().into_owned()).collect()).collect()
    }

    #[test]
    fn a_record_of_one_empty_field_is_two_quotes_so_that_it_reads_back() {
        let text = file(&[&["Name"], &[""], &["x"]], Separator::Comma);
        assert_eq!(text, bom("Name\r\n\"\"\r\nx\r\n"));
        assert_eq!(read_back(text.as_bytes(), Separator::Comma), [["Name"], [""], ["x"]]);
    }

    #[test]
    fn what_is_written_reads_back_as_the_same_records() {
        let rows: Vec<Vec<String>> = vec![
            vec!["Text".into(), "Name".into(), "Note".into()],
            vec!["Desk, oak".into(), "Ana's \"big\" desk".into(), "".into()],
            vec!["line\nbreak".into(), " lead".into(), "trail ".into()],
            vec!["caf\u{e9} \u{1f600}".into(), "tab\there".into(), "semi;colon".into()],
            vec!["\"".into(), "\"\"".into(), "a\r\nb".into()],
        ];
        let header = &rows[0];
        for separator in Separator::ALL {
            let written = write_table(header, &rows[1..], separator, 1 << 20).unwrap();
            assert_eq!(read_back(&written.bytes, separator), rows, "{separator:?}");
        }
    }

    #[test]
    fn a_guarded_field_reads_back_with_its_quote_and_nothing_else_changes() {
        let rows = [vec!["Text".to_owned(), "Number".to_owned()], vec!["=1+2".to_owned(), "-5".to_owned()]];
        let written = write_table(&rows[0], &rows[1..], Separator::Comma, 1 << 20).unwrap();
        assert_eq!(read_back(&written.bytes, Separator::Comma), vec![rows[0].clone(), vec!["'=1+2".to_owned(), "-5".to_owned()]]);
        assert_eq!(written.guarded, 1);
    }

    /// A small deterministic generator, so that the test needs no crate and says the same every run.
    fn next(state: &mut u64) -> u64 {
        *state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        *state >> 33
    }

    #[test]
    fn generated_text_reads_back_whole() {
        const PIECES: [&str; 14] = [",", ";", "\t", "\"", "\r\n", "\n", " ", "a", "Z9", "\u{e9}", "\u{4e2d}", "\u{1f600}", "'", "x"];
        let mut state = 7_u64;
        for round in 0..200 {
            let width = 1 + usize::try_from(next(&mut state) % 5).unwrap();
            let mut records: Vec<Vec<String>> = Vec::new();
            for _ in 0..4 {
                let mut record = Vec::new();
                for _ in 0..width {
                    let mut field = String::new();
                    for _ in 0..(next(&mut state) % 6) {
                        field.push_str(PIECES[usize::try_from(next(&mut state)).unwrap() % PIECES.len()]);
                    }
                    // A field that begins with a tab or a line break is guarded (its own test): here the text goes through as it is.
                    if field.starts_with(['\t', '\r', '\n']) {
                        field.insert(0, 'x');
                    }
                    record.push(field);
                }
                records.push(record);
            }
            let separator = Separator::ALL[round % 3];
            let written = write_table(&records[0], &records[1..], separator, 1 << 20).unwrap();
            assert_eq!(read_back(&written.bytes, separator), records, "round {round}: {separator:?}");
        }
    }
}
