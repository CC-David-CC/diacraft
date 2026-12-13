//! Kani proof harnesses for the help crate: the row Up and Down reach in the list of the Help pane's search (`nav::next_row`). Run with
//! `cargo xtask kani` (`docs/development.md`, Proofs).

use crate::nav::next_row;

/// `next_row` for **every** current row, count of rows and key: never a row past the list, nothing in a list of no rows; Down from the box is the first row and from a row
/// the next one, stopping at the last; Up from the first row is the box and from another row the one before; a row past the list (the list got shorter) is read as the last.
#[kani::proof]
fn a_step_up_or_down_the_search_rows_stays_in_the_list_and_up_from_the_first_is_the_box() {
    let (current, rows, down): (Option<usize>, usize, bool) = (kani::any(), kani::any(), kani::any());
    let got = next_row(current, rows, down);
    if let Some(row) = got {
        assert!(row < rows);
    }
    if rows == 0 {
        assert!(got.is_none());
    } else {
        let last = rows - 1;
        let at = current.map(|c| c.min(last));
        match (at, down) {
            (None, true) => {
                assert!(got == Some(0));
            }
            (None, false) => {
                assert!(got.is_none());
            }
            (Some(c), true) => {
                assert!(got == Some(if c == last { last } else { c + 1 }));
            }
            (Some(c), false) => {
                assert!(got == if c == 0 { None } else { Some(c - 1) });
            }
        }
    }
    kani::cover!(down & (got == Some(rows.wrapping_sub(1))) & current.is_some_and(|c| c >= rows), "a row past a list that got shorter");
    kani::cover!(!down & current.is_some() & got.is_none(), "up from the first row to the box");
    kani::cover!(down & (current == Some(usize::MAX - 1)) & (rows == usize::MAX), "down to the last of the largest list");
}
