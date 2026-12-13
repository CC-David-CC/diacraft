//! Kani proofs of group K23 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! Where Alt and F10 alone are taken from the browser (`alt_keys_safe_in`): exactly where a row of the table names the browser and the kind of window the page is
//! in, for **every** table of up to three rows of any browser and kind (the table `ALT_KEYS_SAFE` holds none until a measurement adds one), every browser, and a tab or a
//! window of its own.

use super::{Browser, WindowKind, alt_keys_safe_in};

/// Every browser the window tells apart.
const BROWSERS: [Browser; 4] = [Browser::Chromium, Browser::Safari, Browser::Firefox, Browser::Other];

/// Any browser.
fn any_browser() -> Browser {
    let i: usize = kani::any();
    kani::assume(i < BROWSERS.len());
    BROWSERS[i]
}

/// Any row: a browser and a kind of window.
fn any_row() -> (Browser, WindowKind) {
    (any_browser(), if kani::any() { WindowKind::OwnWindow } else { WindowKind::Tab })
}

/// Alt and F10 are safe exactly where one of the table's rows is the browser and the kind of window: a window of its own is [`WindowKind::OwnWindow`], a tab is [`WindowKind::Tab`].
#[kani::proof]
#[kani::unwind(5)]
fn alt_keys_are_safe_exactly_where_a_row_names_the_browser_and_its_kind_of_window() {
    let all = [any_row(), any_row(), any_row()];
    let n: usize = kani::any();
    kani::assume(n <= all.len());
    let (browser, own_window) = (any_browser(), kani::any());
    let wanted = (browser, if own_window { WindowKind::OwnWindow } else { WindowKind::Tab });
    let safe = alt_keys_safe_in(&all[..n], browser, own_window);
    assert!(safe == (((n > 0) & (all[0] == wanted)) | ((n > 1) & (all[1] == wanted)) | ((n > 2) & (all[2] == wanted))));
    kani::cover!(safe & (n == 3) & (all[0] != wanted) & (all[1] != wanted), "the third row");
    kani::cover!(!safe & (n == 1) & (all[0].0 == browser), "the browser's row for the other kind of window");
    kani::cover!(!safe & (n == 0), "no row");
}
