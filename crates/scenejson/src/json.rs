//! Borrowed value spans and a bounded lexical pass; no JSON value tree is built.
use crate::{ErrorKind, ImportError, Limits};
use serde::de::IgnoredAny;
use std::ops::Range;

pub(crate) fn clean(bytes: &[u8]) -> &[u8] {
    bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(bytes)
}
fn white(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\r' | b'\n')
}
fn whitespace(bytes: &[u8], pos: &mut usize) {
    while bytes.get(*pos).is_some_and(|b| white(*b)) {
        *pos += 1;
    }
}
fn string_end(bytes: &[u8], start: usize) -> Result<usize, ImportError> {
    let mut p = start.checked_add(1).ok_or_else(ImportError::limit)?;
    while let Some(&b) = bytes.get(p) {
        p += 1;
        if b == b'"' {
            return Ok(p);
        }
        if b == b'\\' {
            p = p.checked_add(1).ok_or_else(ImportError::limit)?;
        }
    }
    Err(ImportError::malformed())
}
fn value_end(bytes: &[u8], start: usize) -> Result<usize, ImportError> {
    match bytes.get(start) {
        Some(b'"') => string_end(bytes, start),
        Some(b'{' | b'[') => {
            let mut depth = 0usize;
            let mut p = start;
            while let Some(&b) = bytes.get(p) {
                match b {
                    b'"' => {
                        p = string_end(bytes, p)?;
                        continue;
                    }
                    b'{' | b'[' => {
                        depth += 1;
                        if depth > 64 {
                            return Err(ImportError::limit());
                        }
                    }
                    b'}' | b']' => {
                        depth = depth.checked_sub(1).ok_or_else(ImportError::malformed)?;
                        if depth == 0 {
                            return Ok(p + 1);
                        }
                    }
                    _ => {}
                }
                p += 1;
            }
            Err(ImportError::malformed())
        }
        Some(_) => {
            let mut p = start;
            while bytes.get(p).is_some_and(|b| !white(*b) && !matches!(b, b',' | b'}' | b']')) {
                p += 1;
            }
            if p == start { Err(ImportError::malformed()) } else { Ok(p) }
        }
        None => Err(ImportError::malformed()),
    }
}

pub(crate) fn preflight(bytes: &[u8], limits: &Limits, work: &mut crate::ReadWork) -> Result<(), ImportError> {
    if bytes.len() > limits.max_file_bytes.min(64 << 20) {
        return Err(ImportError::new(ErrorKind::TooLarge, "scenejson_too_large", "the scene exceeds the input byte limit"));
    }
    let mut p = 0usize;
    let mut depth = 0usize;
    let mut tokens = 0u64;
    while let Some(&b) = bytes.get(p) {
        if white(b) {
            p += 1;
            continue;
        }
        tokens = tokens.checked_add(1).ok_or_else(ImportError::limit)?;
        work.tokens = tokens.min(limits.max_tokens.min(4_000_000));
        if tokens > limits.max_tokens.min(4_000_000) {
            return Err(ImportError::limit());
        }
        match b {
            b'"' => {
                p = string_end(bytes, p)?;
                continue;
            }
            b'{' | b'[' => {
                depth += 1;
                if depth > limits.max_json_depth.min(64) {
                    return Err(ImportError::limit());
                }
            }
            b'}' | b']' => {
                depth = depth.checked_sub(1).ok_or_else(ImportError::malformed)?;
            }
            _ => {}
        }
        p += 1;
    }
    let bytes_price = u64::try_from(bytes.len()).map_err(|_| ImportError::limit())?.checked_mul(3).ok_or_else(ImportError::limit)?;
    let peak = tokens.checked_mul(96).and_then(|n| n.checked_add(bytes_price)).ok_or_else(ImportError::limit)?;
    if peak > limits.max_live_bytes.min(512 << 20) {
        return Err(ImportError::new(
            ErrorKind::OutOfMemory,
            "scenejson_out_of_memory",
            "the scene needs more parsing memory than this read may hold",
        ));
    }
    if bytes_price.checked_add(tokens).ok_or_else(ImportError::limit)? > limits.max_work.min(250_000_000) {
        return Err(ImportError::limit());
    }
    serde_json::from_slice::<IgnoredAny>(bytes).map_err(|_| ImportError::malformed())?;
    Ok(())
}

/// Calls the visitor for root fields, borrowing values directly from the input.
pub(crate) fn object(bytes: &[u8], mut visit: impl FnMut(&str, Range<usize>) -> Result<(), ImportError>) -> Result<(), ImportError> {
    let mut p = 0usize;
    whitespace(bytes, &mut p);
    if bytes.get(p) != Some(&b'{') {
        return Err(ImportError::malformed());
    }
    p += 1;
    loop {
        whitespace(bytes, &mut p);
        if bytes.get(p) == Some(&b'}') {
            return Ok(());
        }
        if bytes.get(p) != Some(&b'"') {
            return Err(ImportError::malformed());
        }
        let end = string_end(bytes, p)?;
        let raw_key = bytes.get(p..end).ok_or_else(ImportError::malformed)?;
        // A hostile unknown key need never be decoded or retained.
        let key: Option<String> =
            if raw_key.len() <= 1538 { Some(serde_json::from_slice(raw_key).map_err(|_| ImportError::malformed())?) } else { None };
        p = end;
        whitespace(bytes, &mut p);
        if bytes.get(p) != Some(&b':') {
            return Err(ImportError::malformed());
        }
        p += 1;
        whitespace(bytes, &mut p);
        let end = value_end(bytes, p)?;
        if let Some(key) = key {
            visit(&key, p..end)?;
        }
        p = end;
        whitespace(bytes, &mut p);
        match bytes.get(p) {
            Some(b',') => p += 1,
            Some(b'}') => return Ok(()),
            _ => return Err(ImportError::malformed()),
        }
    }
}

pub(crate) fn array(bytes: &[u8], mut visit: impl FnMut(&[u8]) -> Result<(), ImportError>) -> Result<(), ImportError> {
    let mut p = 0;
    whitespace(bytes, &mut p);
    if bytes.get(p) != Some(&b'[') {
        return Err(ImportError::malformed());
    }
    p += 1;
    loop {
        whitespace(bytes, &mut p);
        if bytes.get(p) == Some(&b']') {
            return Ok(());
        }
        let end = value_end(bytes, p)?;
        visit(bytes.get(p..end).ok_or_else(ImportError::malformed)?)?;
        p = end;
        whitespace(bytes, &mut p);
        match bytes.get(p) {
            Some(b',') => p += 1,
            Some(b']') => return Ok(()),
            _ => return Err(ImportError::malformed()),
        }
    }
}

/// Count decoded UTF-8 bytes before serde allocates an escaped string.
pub(crate) fn capped_string(raw: &[u8], cap: usize) -> Result<(), ImportError> {
    if raw.first() != Some(&b'"') {
        return Ok(());
    }
    let mut at = 1usize;
    let mut count = 0usize;
    fn hex(raw: &[u8], at: usize) -> Result<u16, ImportError> {
        let mut n = 0u16;
        for c in raw.get(at..at.checked_add(4).ok_or_else(ImportError::limit)?).ok_or_else(ImportError::malformed)? {
            let v = match c {
                b'0'..=b'9' => c - b'0',
                b'a'..=b'f' => c - b'a' + 10,
                b'A'..=b'F' => c - b'A' + 10,
                _ => return Err(ImportError::malformed()),
            };
            n = n * 16 + u16::from(v);
        }
        Ok(n)
    }
    while let Some(c) = raw.get(at) {
        at += 1;
        if *c == b'"' {
            return Ok(());
        }
        let amount = if *c == b'\\' {
            let escape = *raw.get(at).ok_or_else(ImportError::malformed)?;
            at += 1;
            if escape == b'u' {
                let n = hex(raw, at)?;
                at += 4;
                if (0xd800..=0xdbff).contains(&n) {
                    if raw.get(at..at + 2) != Some(b"\\u") {
                        return Err(ImportError::malformed());
                    }
                    let low = hex(raw, at + 2)?;
                    if !(0xdc00..=0xdfff).contains(&low) {
                        return Err(ImportError::malformed());
                    }
                    at += 6;
                    4
                } else if (0xdc00..=0xdfff).contains(&n) {
                    return Err(ImportError::malformed());
                } else if n <= 0x7f {
                    1
                } else if n <= 0x7ff {
                    2
                } else {
                    3
                }
            } else {
                1
            }
        } else {
            1
        };
        count = count.checked_add(amount).ok_or_else(ImportError::limit)?;
        if count > cap {
            return Err(ImportError::limit());
        }
    }
    Err(ImportError::malformed())
}

#[cfg(kani)]
mod kani_proofs {
    //! The bounded lexical pass of the scene JSON reader on hostile bytes. `string_end` and `value_end` over **every** input of up to eight
    //! bytes and from **every** start, and the bracket count of `value_end` over every input of up to six bytes (eight ran out of memory);
    //! `capped_string` over every input of up to eight bytes with no backslash and every cap (ten ran out of memory), and over `\u` escapes of every
    //! value.
    //!
    //! **Not proved here:**
    //! - `object` and `preflight`: both decode with `serde_json` (`object` each key of up to 1538 bytes, `preflight` the whole document), which is out of
    //!   Kani's reach. `object`'s walk is `array`'s with a key and a colon before each value.
    //! - `array`'s walk (each value it visits is a part of the input, not empty, in order and one comma apart): CBMC ran out of time (600 s) over eight
    //!   bytes and again over six. The harness is in commit 954d95636. Each value ends where `value_end` says, which is proved below.
    //! - `capped_string` over inputs with a backslash anywhere: no panic, more room keeps a string taken, and it decodes no more bytes than its raw text
    //!   holds. CBMC ran out of time (600 s) over ten bytes and again over eight, as each of the two harnesses calls `capped_string` twice; both are in
    //!   commit 954d95636. The `\u` harnesses below count each escape exactly.
    //! - The depth cap of 64 in `value_end` and `preflight`: eight bytes open at most eight brackets. The cap is one comparison after each opening bracket.
    //! - That brackets pair by kind: `value_end` counts depth only, so `[}` ends a value (a cover below shows it). `preflight` checks the whole document
    //!   with `serde_json` before any walk, so a scene with such a pair is refused before `object` or `array` sees it.
    use super::*;

    /// The first `n` bytes of `all`, for a length `n` of the checker's choosing, so that a harness covers every input up to `N` bytes.
    fn some_of<const N: usize>(all: &[u8; N]) -> &[u8] {
        let n: usize = kani::any_where(|n| *n <= N);
        &all[..n]
    }

    /// A JSON blank: space, tab, CR or LF.
    fn blank(b: u8) -> bool {
        matches!(b, b' ' | b'\t' | b'\r' | b'\n')
    }

    /// A byte that ends a bare value (a number, `true`, `null`): a blank, a comma or a closing bracket.
    fn ends_a_word(b: u8) -> bool {
        blank(b) || matches!(b, b',' | b'}' | b']')
    }

    /// Whether the quote at `q` closes a string that opens at `start`: `q` comes after `start`, and the backslashes right before it, after `start`,
    /// are even in number, so none of them escapes it.
    fn closes(bytes: &[u8], start: usize, q: usize) -> bool {
        if q <= start || bytes.get(q) != Some(&b'"') {
            return false;
        }
        let mut run = 0usize;
        let mut i = q;
        while i - 1 > start && bytes[i - 1] == b'\\' {
            run += 1;
            i -= 1;
        }
        run % 2 == 0
    }

    /// `string_end` for **every** input of up to eight bytes and **every** start: it ends without a panic, and it gives the place just past the first
    /// quote after `start` that no backslash escapes. With no such quote it refuses, as damaged JSON, or as too complex only for a start at `usize::MAX`.
    #[kani::proof]
    #[kani::unwind(10)]
    fn a_string_ends_just_past_its_first_quote_that_no_backslash_escapes() {
        let all: [u8; 8] = kani::any();
        let bytes = some_of(&all);
        let start: usize = kani::any();
        let first = (0..bytes.len()).find(|&q| closes(bytes, start, q));
        match string_end(bytes, start) {
            Ok(end) => {
                assert!(start < end && end <= bytes.len());
                assert!(bytes[end - 1] == b'"');
                assert!(first == Some(end - 1));
                kani::cover!((end - start > 3) & (bytes[end - 2] == b'\\'), "a quote after two backslashes closes");
                kani::cover!((start + 1..end - 1).any(|q| bytes[q] == b'"'), "an escaped quote inside");
            }
            Err(e) => {
                assert!(first.is_none());
                assert!(e.kind == if start == usize::MAX { ErrorKind::TooComplex } else { ErrorKind::Malformed });
                kani::cover!((start < bytes.len()) & bytes.iter().skip(start.saturating_add(1)).any(|&b| b == b'"'), "only escaped quotes");
            }
        }
    }

    /// `value_end` for **every** input of up to eight bytes and **every** start: no panic, and a value it finds lies inside the input, after its start.
    /// A string ends at a quote and an object or array at a closing bracket; a bare value (a number, `true`, `null`) runs up to its first blank, comma or
    /// closing bracket, or to the end. A start on a blank, a comma or a closing bracket, or past the input, is refused. No loop runs more than eight times; the
    /// unwind is that and the look that ends it, and the proof's memory goes by its square (a string is skipped inside the walk of an object).
    #[kani::proof]
    #[kani::unwind(9)]
    fn a_value_lies_inside_its_input_and_ends_as_its_first_byte_says() {
        let all: [u8; 8] = kani::any();
        let bytes = some_of(&all);
        let n = bytes.len();
        let start: usize = kani::any();
        let got = value_end(bytes, start);
        let Some(&first) = bytes.get(start) else {
            assert!(got.is_err());
            return;
        };
        match first {
            b'"' => {
                if let Ok(end) = got {
                    assert!(start + 2 <= end && end <= n);
                    assert!(bytes[end - 1] == b'"');
                }
                kani::cover!(got.is_ok(), "a string");
            }
            b'{' | b'[' => {
                if let Ok(end) = got {
                    assert!(start + 2 <= end && end <= n);
                    assert!(matches!(bytes[end - 1], b'}' | b']'));
                }
                kani::cover!(got.is_ok(), "an object or array");
            }
            _ if ends_a_word(first) => {
                assert!(got.is_err());
            }
            _ => {
                let stop = (start..n).find(|&i| ends_a_word(bytes[i])).unwrap_or(n);
                assert!(matches!(got, Ok(end) if end == stop));
                kani::cover!(stop < n, "a bare value before a separator");
            }
        }
    }

    /// `value_end` of an object or array, for **every** input of up to six bytes with no quote in it and **every** start on an opening bracket: it
    /// ends just past the shortest part from `start` that holds as many closing brackets as opening ones, and refuses, as damaged JSON, when no part does.
    /// (Eight bytes ran out of memory.)
    #[kani::proof]
    #[kani::unwind(8)]
    fn a_bracketed_value_without_quotes_ends_where_its_brackets_first_balance() {
        let all: [u8; 6] = kani::any();
        let bytes = some_of(&all);
        let n = bytes.len();
        kani::assume(bytes.iter().all(|&b| b != b'"'));
        let start: usize = kani::any();
        kani::assume(matches!(bytes.get(start), Some(b'{' | b'[')));
        let balanced = |k: usize| {
            let (mut open, mut close) = (0usize, 0usize);
            for &b in &bytes[start..k] {
                match b {
                    b'{' | b'[' => open += 1,
                    b'}' | b']' => close += 1,
                    _ => {}
                }
            }
            open == close
        };
        let first = (start + 1..=n).find(|&k| balanced(k));
        match value_end(bytes, start) {
            Ok(end) => {
                assert!(first == Some(end));
                kani::cover!(end - start == 4, "two levels deep");
                kani::cover!((bytes[start] == b'[') & (bytes[end - 1] == b'}'), "brackets of two kinds pair");
            }
            Err(e) => {
                assert!(first.is_none());
                assert!(e.kind == ErrorKind::Malformed);
            }
        }
    }

    /// `capped_string` for **every** input of up to eight bytes with no backslash, and **every** cap: a value that is no string is taken; a string is
    /// taken exactly when it closes and its bytes number at most `cap`. It is refused as too complex once its bytes pass the cap before a closing quote,
    /// and as damaged JSON when it ends first. (Ten bytes ran out of memory.)
    #[kani::proof]
    #[kani::unwind(10)]
    fn a_capped_string_without_escapes_is_taken_exactly_when_it_closes_within_the_cap() {
        let all: [u8; 8] = kani::any();
        let raw = some_of(&all);
        let n = raw.len();
        kani::assume(raw.iter().all(|&b| b != b'\\'));
        let cap: usize = kani::any();
        let got = capped_string(raw, cap);
        if raw.first() != Some(&b'"') {
            assert!(got.is_ok());
            return;
        }
        let kind = got.as_ref().err().map(|e| e.kind);
        match (1..n).find(|&q| raw[q] == b'"') {
            Some(q) if q - 1 <= cap => {
                assert!(kind.is_none());
            }
            Some(_) => {
                assert!(kind == Some(ErrorKind::TooComplex));
            }
            None if n - 1 > cap => {
                assert!(kind == Some(ErrorKind::TooComplex));
            }
            None => {
                assert!(kind == Some(ErrorKind::Malformed));
            }
        }
        kani::cover!(kind.is_none() & (n >= 4), "a string of two bytes or more taken");
    }

    /// A `\u` escape of **every** four bytes, as the whole string `"\uXXXX"`, and **every** cap: taken exactly when the four bytes are hex digits of a
    /// character that is no surrogate, and the cap holds its length in UTF-8. A lone surrogate, high or low, and a byte that is no hex digit are damaged
    /// JSON.
    #[kani::proof]
    #[kani::unwind(10)]
    fn a_unicode_escape_counts_the_utf8_bytes_of_its_character() {
        let digits: [u8; 4] = kani::any();
        let raw = [b'"', b'\\', b'u', digits[0], digits[1], digits[2], digits[3], b'"'];
        let cap: usize = kani::any();
        let value = digits.iter().try_fold(0u32, |v, &d| char::from(d).to_digit(16).map(|h| v * 16 + h));
        let got = capped_string(&raw, cap);
        let kind = got.as_ref().err().map(|e| e.kind);
        match value.and_then(char::from_u32) {
            Some(c) if c.len_utf8() <= cap => {
                assert!(kind.is_none());
            }
            Some(_) => {
                assert!(kind == Some(ErrorKind::TooComplex));
            }
            None => {
                assert!(kind == Some(ErrorKind::Malformed));
            }
        }
        kani::cover!((value == Some(0xdc00)) & (kind == Some(ErrorKind::Malformed)), "a lone low surrogate");
        kani::cover!((value == Some(0xd800)) & (kind == Some(ErrorKind::Malformed)), "a lone high surrogate");
        kani::cover!(kind.is_none() & (value == Some(0x20ac)), "three bytes");
    }

    /// The four hex digits of `n`. With `any_case`, each digit past 9 is in a case of the checker's choosing; without it, in lower case.
    fn hex4(n: u16, any_case: bool) -> [u8; 4] {
        let mut out = [0u8; 4];
        for (i, slot) in out.iter_mut().enumerate() {
            let d = ((n >> (12 - 4 * i)) & 0xf) as u8;
            let upper = any_case && kani::any::<bool>();
            *slot = if d < 10 {
                b'0' + d
            } else if upper {
                b'A' + d - 10
            } else {
                b'a' + d - 10
            };
        }
        out
    }

    /// Two `\u` escapes of **every** two values, as the whole string `"\uXXXX\uYYYY"`, and **every** cap: taken exactly when the two values decode as
    /// UTF-16 (`char::decode_utf16`) and the cap holds the characters' length in UTF-8. Refused as too complex when they decode but do not fit, and as
    /// damaged JSON when they do not decode (with a cap of 3 or more, so that no earlier character passes it first). The digits are in lower case: the
    /// two harnesses beside this one take digits of either case. (Digits of either case ran out of memory.)
    #[kani::proof]
    #[kani::unwind(10)]
    fn two_unicode_escapes_are_taken_exactly_when_they_decode_as_utf16() {
        let (first, second): (u16, u16) = (kani::any(), kani::any());
        let (h, l) = (hex4(first, false), hex4(second, false));
        let raw = [b'"', b'\\', b'u', h[0], h[1], h[2], h[3], b'\\', b'u', l[0], l[1], l[2], l[3], b'"'];
        let cap: usize = kani::any();
        let mut whole = true;
        let mut total = 0usize;
        for c in char::decode_utf16([first, second]) {
            match c {
                Ok(c) => total += c.len_utf8(),
                Err(_) => whole = false,
            }
        }
        let got = capped_string(&raw, cap);
        let kind = got.as_ref().err().map(|e| e.kind);
        assert!(kind.is_none() == (whole && total <= cap));
        if whole && total > cap {
            assert!(kind == Some(ErrorKind::TooComplex));
        }
        if !whole && cap >= 3 {
            assert!(kind == Some(ErrorKind::Malformed));
        }
        kani::cover!(kind.is_none() & (total == 4), "a surrogate pair");
        kani::cover!(kind.is_none() & (total == 2), "two characters of one byte");
        kani::cover!(!whole & (0xd800..=0xdbff).contains(&first), "a high surrogate before something else");
    }

    /// A high surrogate followed by **every** six bytes, as `"\uD8XX` + the six + `"`, and **every** cap: taken exactly when the six bytes are `\u` and
    /// the hex digits of a low surrogate, and the cap holds the four bytes of the pair in UTF-8. Anything else after a high surrogate is damaged JSON.
    #[kani::proof]
    #[kani::unwind(10)]
    fn a_high_surrogate_is_taken_only_with_a_low_one_after_it() {
        let high: u16 = kani::any_where(|h| (0xd800..=0xdbff).contains(h));
        let h = hex4(high, true);
        let t: [u8; 6] = kani::any();
        let raw = [b'"', b'\\', b'u', h[0], h[1], h[2], h[3], t[0], t[1], t[2], t[3], t[4], t[5], b'"'];
        let cap: usize = kani::any();
        let low = t[2..].iter().try_fold(0u32, |v, &d| char::from(d).to_digit(16).map(|x| v * 16 + x));
        let paired = t[0] == b'\\' && t[1] == b'u' && low.is_some_and(|v| (0xdc00..=0xdfff).contains(&v));
        let got = capped_string(&raw, cap);
        let kind = got.as_ref().err().map(|e| e.kind);
        if !paired {
            assert!(kind == Some(ErrorKind::Malformed));
        } else if cap >= 4 {
            assert!(kind.is_none());
        } else {
            assert!(kind == Some(ErrorKind::TooComplex));
        }
        kani::cover!(paired & kind.is_none(), "a pair taken");
        kani::cover!((t[0] == b'\\') & (t[1] == b'u') & low.is_some_and(|v| v < 0xdc00), "a second escape that is no low surrogate");
    }
}
