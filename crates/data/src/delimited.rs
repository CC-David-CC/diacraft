use crate::{Cell, Error, MAX_CELLS, MAX_COLUMNS, MAX_FIELD_CHARS, MAX_ROWS};

/// The most bytes a delimited cell holds: a field of [`MAX_FIELD_CHARS`] four-byte characters, with room for the quotes a writer adds.
const MAX_DELIMITED_CELL_BYTES: usize = 4 * MAX_FIELD_CHARS + 64;

/// The delimiter of a text file nobody chose one for: a comma, unless the first line that holds anything has no comma outside quotes and has a semicolon (then a
/// semicolon) or a tab (then a tab).
pub(crate) fn default_delimiter(text: &str) -> char {
    let (mut comma, mut semicolon, mut tab) = (false, false, false);
    let (mut quoted, mut any) = (false, false);
    for ch in text.chars() {
        match ch {
            '"' => quoted = !quoted,
            '\r' | '\n' if !quoted => {
                if any {
                    break;
                }
                continue;
            }
            ',' if !quoted => comma = true,
            ';' if !quoted => semicolon = true,
            '\t' if !quoted => tab = true,
            _ => {}
        }
        any = true;
    }
    match (comma, semicolon, tab) {
        (false, true, _) => ';',
        (false, false, true) => '\t',
        _ => ',',
    }
}

/// Delimiters and record ends belong to the field inside quotes. A line with nothing on it is skipped. A refusal names the line its record starts on.
pub(crate) fn read(text: &str, delimiter: char) -> Result<Vec<Vec<Cell>>, Error> {
    let mut chars = text.chars().peekable();
    let mut records = Records::default();
    let mut field = String::new();
    let mut quoted = false;
    let mut closed = false;
    // Whether the record being read holds a character: a line with none is no record.
    let mut open = false;
    // The line being read, and the line the record being read starts on.
    let mut line = 1usize;
    let mut start = 1usize;
    while let Some(ch) = chars.next() {
        if ch == '\0' {
            return Err(Error::Line { line: start, problem: "NUL in delimited text" });
        }
        if quoted {
            if ch != '"' {
                // CRLF is one line end: it is counted at its LF.
                if ch == '\n' || (ch == '\r' && chars.peek() != Some(&'\n')) {
                    line += 1;
                }
                push(&mut field, ch)?;
            } else if chars.next_if_eq(&'"').is_some() {
                push(&mut field, '"')?;
            } else {
                quoted = false;
                closed = true;
            }
        } else if ch == '\n' || ch == '\r' {
            if ch == '\r' {
                chars.next_if_eq(&'\n');
            }
            if open {
                records.field(std::mem::take(&mut field), closed)?;
                records.end_row(start)?;
            }
            (open, closed) = (false, false);
            line += 1;
            start = line;
        } else if ch == delimiter {
            records.field(std::mem::take(&mut field), closed)?;
            (open, closed) = (true, false);
        } else if closed {
            return Err(Error::Line { line: start, problem: "unexpected text after a closing quote" });
        } else if ch == '"' {
            if !field.is_empty() {
                return Err(Error::Line { line: start, problem: "quote inside an unquoted field" });
            }
            (open, quoted) = (true, true);
        } else {
            push(&mut field, ch)?;
            open = true;
        }
    }
    if quoted {
        return Err(Error::Line { line: start, problem: "unterminated quoted field" });
    }
    if open {
        records.field(field, closed)?;
        records.end_row(start)?;
    }
    if records.rows.is_empty() {
        return Err(Error::Empty);
    }
    Ok(records.rows)
}

fn push(s: &mut String, ch: char) -> Result<(), Error> {
    if s.len() + ch.len_utf8() > MAX_DELIMITED_CELL_BYTES {
        return Err(Error::Limit("cell text bytes"));
    }
    s.push(ch);
    Ok(())
}

#[derive(Default)]
struct Records {
    rows: Vec<Vec<Cell>>,
    row: Vec<Cell>,
    count: usize,
}

impl Records {
    fn field(&mut self, text: String, quoted: bool) -> Result<(), Error> {
        if self.row.len() == MAX_COLUMNS {
            return Err(Error::Limit("columns"));
        }
        if self.count == MAX_CELLS {
            return Err(Error::Limit("cells"));
        }
        self.row.push(if text.is_empty() && !quoted { Cell::Blank } else { Cell::Text(text.into()) });
        self.count += 1;
        Ok(())
    }

    /// Ends the record that starts on `line`. One with fewer fields than the first is filled with blanks; one with more is refused.
    fn end_row(&mut self, line: usize) -> Result<(), Error> {
        if self.rows.len() == MAX_ROWS {
            return Err(Error::Limit("rows"));
        }
        if let Some(first) = self.rows.first().map(Vec::len) {
            let found = self.row.len();
            if found > first {
                return Err(Error::Fields { line, found, first });
            }
            while self.row.len() < first {
                self.field(String::new(), false)?;
            }
        }
        self.rows.push(std::mem::take(&mut self.row));
        Ok(())
    }
}

#[cfg(kani)]
mod kani_proofs {
    //! The delimiter of a text file nobody chose one for, on short ASCII texts.
    //!
    //! **Not proved here:** texts with characters past ASCII, and longer texts; the unit tests hold them. `read` is out of Kani's reach: with
    //! the rows, cells and texts it builds, every ASCII text of four characters ran past 600 s, and so did every one with no quote and no NUL. Its limits (rows,
    //! columns, cells, cell bytes) are each checked before the push they guard; the unit tests hold its records.
    use super::*;

    fn line_end(b: u8) -> bool {
        b == b'\r' || b == b'\n'
    }

    /// Whether the byte at `i` stands outside quotes: an even number of double quotes come before it.
    fn outside_quotes(bytes: &[u8], i: usize) -> bool {
        bytes[..i].iter().filter(|&&b| b == b'"').count() % 2 == 0
    }

    /// `default_delimiter` for **every** ASCII text of six characters. The first line that holds anything runs from its first character that is no line end to
    /// the next line end outside quotes. The delimiter is a semicolon exactly when that line has no comma outside quotes and has a semicolon outside quotes; a tab
    /// exactly when it has a tab and neither of those; a comma otherwise.
    #[kani::proof]
    #[kani::unwind(8)]
    fn the_default_delimiter_of_six_characters_is_told_from_the_first_line_that_holds_anything() {
        let bytes: [u8; 6] = kani::any();
        kani::assume(bytes.is_ascii());
        let Ok(text) = core::str::from_utf8(&bytes) else { return };
        let found = default_delimiter(text);
        let (mut comma, mut semicolon, mut tab) = (false, false, false);
        if let Some(start) = bytes.iter().position(|&b| !line_end(b)) {
            let end = (start + 1..bytes.len()).find(|&i| line_end(bytes[i]) && outside_quotes(&bytes, i)).unwrap_or(bytes.len());
            for i in start..end {
                if outside_quotes(&bytes, i) {
                    comma |= bytes[i] == b',';
                    semicolon |= bytes[i] == b';';
                    tab |= bytes[i] == b'\t';
                }
            }
        }
        assert!(matches!(found, ',' | ';' | '\t'));
        assert!((found == ';') == (!comma && semicolon));
        assert!((found == '\t') == (!comma && !semicolon && tab));
        let blank_first = line_end(bytes[0]);
        let any_comma = bytes.iter().any(|&b| b == b',');
        let any_semicolon = bytes.iter().any(|&b| b == b';');
        kani::cover!((found == ';') & blank_first, "a semicolon after a blank line");
        kani::cover!((found == ';') & any_comma, "a semicolon, with a comma inside quotes or on a later line");
        kani::cover!((found == ',') & semicolon, "a comma and a semicolon: the comma");
        kani::cover!((found == ',') & !semicolon & any_semicolon, "a semicolon inside quotes or on a later line: the comma");
        kani::cover!(found == '\t', "a tab");
    }
}
