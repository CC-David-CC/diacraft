//! Kani proof harnesses for the SVG crate's web page: the writer's last look at a link's address (`html::allowed_href`), on hostile
//! texts. Run with `cargo xtask kani` (`docs/development.md`, Proofs).
//!
//! **Not proved here:** addresses with characters past ASCII (whether one is a control character or a blank is Unicode's table: the rule read off it would be the code's
//! own), and addresses of other lengths than those below; `html::lang_attr` (it trims by Unicode's table, the trap of a text through `trim`) and `html::cell` (a cut by
//! characters, then `format!`). Their unit tests hold them.

use crate::html::allowed_href;

/// Whether `b` is a byte no address in a link may hold: a control character, a blank, a quote, an angle bracket, a backslash or a backtick.
fn refused(b: u8) -> bool {
    b < 0x20 || b == 0x7F || matches!(b, b' ' | b'"' | b'<' | b'>' | b'\\' | b'`')
}

/// Whether `bytes` start with `scheme`, letters in any case.
fn starts_with_scheme(bytes: &[u8], scheme: &[u8]) -> bool {
    bytes.len() > scheme.len() && bytes.iter().zip(scheme).all(|(b, s)| b.to_ascii_lowercase() == *s)
}

macro_rules! href_harnesses {
    ($($name:ident: $n:literal),* $(,)?) => {
        $(
            /// `allowed_href` for **every** address of this many ASCII characters: true exactly when it holds no control character, blank, quote, angle bracket,
            /// backslash or backtick, and it is `#` and a name of letters, digits and hyphens, or starts with `http://`, `https://`, `ftp://`, `ftps://` or `mailto:` in
            /// any case and has more after it.
            #[kani::proof]
            #[kani::unwind(12)]
            fn $name() {
                let bytes: [u8; $n] = kani::any();
                kani::assume(bytes.is_ascii());
                let Ok(href) = String::from_utf8(bytes.to_vec()) else { return };
                let clean = !bytes.iter().any(|&b| refused(b));
                let anchor = bytes[0] == b'#' && $n > 1 && bytes[1..].iter().all(|&b| b.is_ascii_alphanumeric() || b == b'-');
                let scheme = [&b"http://"[..], b"https://", b"ftp://", b"ftps://", b"mailto:"].iter().any(|s| starts_with_scheme(&bytes, s));
                let want = clean && if bytes[0] == b'#' { anchor } else { scheme };
                let got = allowed_href(&href);
                assert!(got == want);
                kani::cover!(got & anchor, "an anchor");
                kani::cover!(got & scheme, "an address of a scheme");
                kani::cover!(!got & !clean & scheme, "a scheme with a refused character");
            }
        )*
    };
}

href_harnesses! {
    an_address_of_seven_characters_is_allowed_exactly_as_an_anchor_or_a_scheme_with_more: 7,
    an_address_of_nine_characters_is_allowed_exactly_as_an_anchor_or_a_scheme_with_more: 9,
}
