//! Kani proofs of group K23 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! The character a KeyTips box takes from a key (`character`), for **every** key egui has: one exactly for the 26 letters and the ten digits, upper case. And
//! where a box is moved to be inside the screen (`inside`), one axis at a time, for every box and screen on a grid of 1/64 point as far as 65,536 points either way: not moved
//! at all when it was inside.
//!
//! **Out of reach: that a box no larger than the screen is moved inside it and keeps its size, on a grid.** CBMC ran past 600 s on the grid above and past 900 s again on
//! whole points as far as 4,096 points either way, for each axis: the moved box chains more `f32` sums than the box that stays.
//!
//! **Not proved: the same of `inside` for any finite numbers.** It is false by rounding: a box moved inward can start or end one `f32` step outside the screen, and its size
//! can differ by one step, because the box is moved by the difference of two numbers and egui's `Rect::translate` adds its size back to the moved corner. A box one step of
//! 1/10,000,000 point outside a screen looks the same (the red harness is on the branch task/KANI.ALL.K23-red).

use egui::{Key, Rect, pos2};

use super::{character, inside};

/// The keys a KeyTips box can hold, with their characters (a box holds letters and digits only): every other key has none.
fn letter_or_digit(key: Key) -> Option<char> {
    match key {
        Key::A => Some('A'),
        Key::B => Some('B'),
        Key::C => Some('C'),
        Key::D => Some('D'),
        Key::E => Some('E'),
        Key::F => Some('F'),
        Key::G => Some('G'),
        Key::H => Some('H'),
        Key::I => Some('I'),
        Key::J => Some('J'),
        Key::K => Some('K'),
        Key::L => Some('L'),
        Key::M => Some('M'),
        Key::N => Some('N'),
        Key::O => Some('O'),
        Key::P => Some('P'),
        Key::Q => Some('Q'),
        Key::R => Some('R'),
        Key::S => Some('S'),
        Key::T => Some('T'),
        Key::U => Some('U'),
        Key::V => Some('V'),
        Key::W => Some('W'),
        Key::X => Some('X'),
        Key::Y => Some('Y'),
        Key::Z => Some('Z'),
        Key::Num0 => Some('0'),
        Key::Num1 => Some('1'),
        Key::Num2 => Some('2'),
        Key::Num3 => Some('3'),
        Key::Num4 => Some('4'),
        Key::Num5 => Some('5'),
        Key::Num6 => Some('6'),
        Key::Num7 => Some('7'),
        Key::Num8 => Some('8'),
        Key::Num9 => Some('9'),
        _ => None,
    }
}

/// For every key of egui's list (which holds every key: egui's own test, and the first assertion here), `character` is the table's: a letter or a digit, upper case, for the 36
/// keys that are one, and nothing for the rest, whose names (`F1`, `Period`, `Down`) are longer than one character.
#[kani::proof]
fn a_key_gives_a_box_a_character_exactly_when_it_is_a_letter_or_a_digit_and_upper_case() {
    assert!(Key::ALL.len() == Key::Clear as usize + 1);
    let i: usize = kani::any();
    kani::assume(i < Key::ALL.len());
    let key = Key::ALL[i];
    let got = character(key);
    assert!(got == letter_or_digit(key));
    if let Some(c) = got {
        assert!(c.is_ascii_uppercase() | c.is_ascii_digit());
    }
    kani::cover!(key == Key::Z, "the last letter");
    kani::cover!(key == Key::Num0, "a digit");
    kani::cover!((key == Key::F1) & got.is_none(), "a key whose name starts with a letter");
}

/// The finest a coordinate is here, 1/64 point, and how far the grid goes, 65,536 points either way (2^22 steps: every sum and difference of two of them is a whole `f32`).
const STEPS: i32 = 64;
const FAR: i32 = 65_536 * STEPS;

/// A point on the grid, as its number of steps.
fn on_grid() -> i32 {
    let n: i32 = kani::any();
    kani::assume((-FAR <= n) & (n <= FAR));
    n
}

/// The coordinate of `n` steps.
fn coordinate(n: i32) -> f32 {
    n as f32 / STEPS as f32
}

/// A box and a screen whose sides along the axis (x when `x`) are `(a, b)` and `(s, t)`; along the other axis the box is inside the screen, at 10..20 of 0..100.
fn on_axis(x: bool, (a, b): (f32, f32), (s, t): (f32, f32)) -> (Rect, Rect) {
    if x {
        (Rect::from_min_max(pos2(a, 10.0), pos2(b, 20.0)), Rect::from_min_max(pos2(s, 0.0), pos2(t, 100.0)))
    } else {
        (Rect::from_min_max(pos2(10.0, a), pos2(20.0, b)), Rect::from_min_max(pos2(0.0, s), pos2(100.0, t)))
    }
}

/// A box and a screen on the grid along one axis, the box no larger than the screen: their steps.
fn box_and_screen() -> (i32, i32, i32, i32) {
    let (a, b, s, t) = (on_grid(), on_grid(), on_grid(), on_grid());
    kani::assume((a <= b) & (s <= t) & (b - a <= t - s));
    (a, b, s, t)
}

macro_rules! inside_one_axis {
    ($x:expr, $kept:ident) => {
        /// On the grid, a box inside the screen is not moved.
        #[kani::proof]
        fn $kept() {
            let (a, b, s, t) = box_and_screen();
            kani::assume((s <= a) & (b <= t));
            let (r, screen) = on_axis($x, (coordinate(a), coordinate(b)), (coordinate(s), coordinate(t)));
            assert!(inside(r, screen) == r);
            kani::cover!((a == s) & (b == t), "a box that is the screen");
        }
    };
}

inside_one_axis!(true, a_box_inside_the_screen_across_is_not_moved_on_the_grid);
inside_one_axis!(false, a_box_inside_the_screen_up_or_down_is_not_moved_on_the_grid);
