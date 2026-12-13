use crate::{Error, MAX_CELLS, MAX_COLUMNS, MAX_ROWS};

/// One-based locations as recorded in the workbook.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Address {
    pub row: usize,
    pub col: usize,
}

impl Address {
    pub fn parse(s: &str) -> Option<Self> {
        let mut letters = s.strip_prefix('$').unwrap_or(s);
        let end = letters.bytes().position(|b| !b.is_ascii_alphabetic())?;
        let row = letters.get(end..)?;
        let row = row.strip_prefix('$').unwrap_or(row);
        if row.is_empty() || !row.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let row: usize = row.parse().ok()?;
        letters = letters.get(..end)?;
        let col = letters.bytes().try_fold(0usize, |n, b| n.checked_mul(26)?.checked_add(usize::from(b.to_ascii_uppercase() - b'A' + 1)))?;
        ((1..=1_048_576).contains(&row) && (1..=16_384).contains(&col)).then_some(Self { row, col })
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Area {
    pub first: Address,
    pub last: Address,
}

impl Area {
    pub fn dimensions(self) -> Result<(usize, usize), Error> {
        let height = self.last.row.checked_sub(self.first.row).ok_or(Error::Invalid("reversed range"))? + 1;
        let width = self.last.col.checked_sub(self.first.col).ok_or(Error::Invalid("reversed range"))? + 1;
        if height > MAX_ROWS || width > MAX_COLUMNS || height.saturating_mul(width) > MAX_CELLS {
            return Err(Error::Limit("table dimensions"));
        }
        Ok((height, width))
    }

    pub fn contains(self, a: Address) -> bool {
        (self.first.row..=self.last.row).contains(&a.row) && (self.first.col..=self.last.col).contains(&a.col)
    }

    pub fn extend(&mut self, a: Address) {
        self.first.row = self.first.row.min(a.row);
        self.first.col = self.first.col.min(a.col);
        self.last.row = self.last.row.max(a.row);
        self.last.col = self.last.col.max(a.col);
    }
}

/// A range as a person types it: `Sheet1!A1:D20` (a sheet's name in single quotes where it needs them, `'My Sheet'!A1:D20`), or `A1:D20` of the first worksheet, which names no sheet
/// and so must give both corners: a lone `AB12` may be a name.
pub(crate) fn typed(text: &str) -> Option<(Option<String>, Area)> {
    let text = text.trim();
    if text.contains('!') {
        let (sheet, area) = named_area(text)?;
        return Some((Some(sheet), area));
    }
    let (first, last) = text.split_once(':')?;
    Some((None, Area { first: Address::parse(first)?, last: Address::parse(last)? }))
}

/// `area` of the worksheet `sheet` as a person types it, without `$` signs: the sheet's name is in single quotes when it holds more than ASCII letters, digits and `_`.
pub(crate) fn written(sheet: &str, area: Area) -> String {
    let plain = !sheet.is_empty() && sheet.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    let sheet = if plain { sheet.to_owned() } else { format!("'{}'", sheet.replace('\'', "''")) };
    let corner = |a: Address| format!("{}{}", letters(a.col), a.row);
    format!("{sheet}!{}:{}", corner(area.first), corner(area.last))
}

/// The letters of a column counted from 1: `A`, `Z`, `AA`.
fn letters(col: usize) -> String {
    let mut left = col;
    let mut backwards = Vec::new();
    while left > 0 {
        let digit = (left - 1) % 26;
        // `digit` is under 26.
        backwards.push(char::from(b'A' + u8::try_from(digit).unwrap_or(0)));
        left = (left - 1) / 26;
    }
    backwards.into_iter().rev().collect()
}

/// Only a static, local rectangle can be selected. Expressions, unions and external references
/// are never evaluated. Quoted worksheet names escape an apostrophe by doubling it.
pub(crate) fn named_area(text: &str) -> Option<(String, Area)> {
    let (sheet, cells) = text.trim().rsplit_once('!')?;
    let name = if let Some(quoted) = sheet.strip_prefix('\'') { quoted.strip_suffix('\'')?.replace("''", "'") } else { sheet.to_owned() };
    if name.contains(['[', ']']) {
        return None;
    }
    let (first, last) = cells.split_once(':').unwrap_or((cells, cells));
    let area = Area { first: Address::parse(first)?, last: Address::parse(last)? };
    Some((name, area))
}

#[cfg(kani)]
mod kani_proofs {
    //! The letters of a column (`letters`) and the reading of a cell's address (`Address::parse`), over the columns of a worksheet, 1 to 16,384
    //! (`A` to `XFD`). The two halves of their round trip are proved apart: a column's letters count up to that column, and typed letters read as the column
    //! they count up to. Letters of one to three capitals count up to distinct columns (each is a numeral of bijective base 26), so a column reads back from its
    //! letters as itself, and the letters of a column read are the typed ones in capitals.
    //!
    //! **Not proved here:** the round trip in one harness, either way (out of memory at 20 GB); rows past 1; and `typed` and `named_area`, which split symbolic
    //! text (out of Kani's reach). The unit tests hold them.
    use super::*;

    /// The column one to three ASCII letters count up to: `A` is 1, `Z` 26, `AA` 27, in either case.
    fn count(letters: &[u8]) -> usize {
        letters.iter().fold(0, |v, &b| v * 26 + usize::from(b.to_ascii_uppercase() - b'A') + 1)
    }

    macro_rules! letters_count_up_to_their_column {
        ($($name:ident: $first:literal to $last:literal, $n:literal, unwind $unwind:literal;)*) => {
            $(
                /// For **every** column from the first to the last of this many letters: its letters are that many capitals, and they count up to that column. The three
                /// harnesses together hold every column of a worksheet, 1 to 16,384: one letter up to `Z`, 26, two up to `ZZ`, 702, and three up to `XFD`. Every loop
                /// runs once for each letter, and the unwind is that and the look that ends it. (One harness over all of them took 15 GB.)
                #[kani::proof]
                #[kani::unwind($unwind)]
                fn $name() {
                    // Sixteen bits hold every column of a worksheet, and leave the solver a division of small numbers.
                    let col = usize::from(kani::any::<u16>());
                    kani::assume(($first..=$last).contains(&col));
                    let text = letters(col);
                    assert!(text.len() == $n);
                    assert!(text.bytes().all(|b| b.is_ascii_uppercase()));
                    assert!(count(text.as_bytes()) == col);
                    kani::cover!(col == $first, "the first column of this many letters");
                    kani::cover!(col == $last, "the last column of this many letters");
                }
            )*
        };
    }

    letters_count_up_to_their_column! {
        the_letter_of_every_column_up_to_z_counts_up_to_it: 1 to 26, 1, unwind 2;
        the_two_letters_of_every_column_up_to_zz_count_up_to_it: 27 to 702, 2, unwind 3;
        the_three_letters_of_every_column_up_to_xfd_count_up_to_it: 703 to 16_384, 3, unwind 4;
    }

    /// For **every** one to three ASCII letters of either case, with or without a `$` before the letters and before the row, and row 1: the address reads
    /// exactly when the letters count up to at most 16,384, and then as the column they count up to, on row 1.
    #[kani::proof]
    #[kani::unwind(7)]
    fn typed_column_letters_read_as_the_column_they_count_up_to() {
        let typed: [u8; 3] = kani::any();
        let n: usize = kani::any();
        kani::assume((1..=3).contains(&n));
        kani::assume(typed[..n].iter().all(u8::is_ascii_alphabetic));
        let (dollar_col, dollar_row): (bool, bool) = (kani::any(), kani::any());
        let mut buf = [0u8; 6];
        let mut len = 0;
        if dollar_col {
            buf[len] = b'$';
            len += 1;
        }
        for &b in &typed[..n] {
            buf[len] = b;
            len += 1;
        }
        if dollar_row {
            buf[len] = b'$';
            len += 1;
        }
        buf[len] = b'1';
        len += 1;
        let text = core::str::from_utf8(&buf[..len]);
        assert!(text.is_ok());
        let Ok(text) = text else { return };
        let value = count(&typed[..n]);
        let address = Address::parse(text);
        assert!(address.is_some() == (value <= 16_384));
        assert!(address.is_none_or(|a| a.row == 1 && a.col == value));
        let lower = typed[..n].iter().any(u8::is_ascii_lowercase);
        kani::cover!(address.is_some() & dollar_col & dollar_row & lower, "$x$1 in small letters");
        kani::cover!(address.is_none() & (n == 3), "past XFD");
    }
}
