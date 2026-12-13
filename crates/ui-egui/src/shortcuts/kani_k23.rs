//! Kani proofs of group K23 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! The browser version's KeyTips keys, exactly by their tables: the chord (`is_keytips_chord`) for **every**
//! system egui knows, every key or none at the key's place and as its name, and every set of modifiers; and Alt or F10 alone (`is_alt_or_f10_alone`) for a browser's `key` and
//! `code` texts from the lists below (each the text or a near miss of it: case, a blank, one character more or less) and every set of modifiers. The texts are a list and the
//! pick among them is free: a free text is out of Kani's reach (the survey's "Symbolic text").

use egui::os::OperatingSystem;
use egui::{Key, Modifiers};

use super::{is_alt_or_f10_alone, is_keytips_chord};

/// Every system egui knows.
const SYSTEMS: [OperatingSystem; 6] =
    [OperatingSystem::Unknown, OperatingSystem::Android, OperatingSystem::IOS, OperatingSystem::Nix, OperatingSystem::Mac, OperatingSystem::Windows];

/// Any key of egui's, or none.
fn any_key() -> Option<Key> {
    if kani::any() {
        let i: usize = kani::any();
        kani::assume(i < Key::ALL.len());
        Some(Key::ALL[i])
    } else {
        None
    }
}

/// The table of the modifiers the chord is held with, by whether the system is a Mac, then Alt, Control and Command held: Control alone on a Mac, Alt alone elsewhere. Shift
/// and egui's `command` (Command on a Mac, Control elsewhere) are not in it.
fn chord_held(mac: bool, alt: bool, ctrl: bool, mac_cmd: bool) -> bool {
    matches!((mac, alt, ctrl, mac_cmd), (true, false, true, false) | (false, true, false, false))
}

/// The chord is the key at Period's place (the key's name only where there is no place) with the table's modifiers, on every system, for every key: **the place decides, not
/// the character**.
#[kani::proof]
fn the_keytips_chord_is_the_key_at_periods_place_with_alt_alone_or_control_alone_on_a_mac() {
    let pick: usize = kani::any();
    kani::assume(pick < SYSTEMS.len());
    let os = SYSTEMS[pick];
    let (position, key) = (any_key(), any_key());
    let modifiers = Modifiers { alt: kani::any(), ctrl: kani::any(), shift: kani::any(), mac_cmd: kani::any(), command: kani::any() };
    let at_period = match position {
        Some(place) => place == Key::Period,
        None => key == Some(Key::Period),
    };
    let chord = is_keytips_chord(os, position, key, modifiers);
    assert!(chord == (chord_held(os == OperatingSystem::Mac, modifiers.alt, modifiers.ctrl, modifiers.mac_cmd) & at_period));
    kani::cover!(chord & (os == OperatingSystem::Mac) & modifiers.shift, "Control and Shift at Period's place on a Mac");
    kani::cover!(chord & (os == OperatingSystem::Windows) & (key == Some(Key::Colon)), "Alt at Period's place where the layout types a colon");
    kani::cover!(!chord & (position == Some(Key::Minus)) & (key == Some(Key::Period)) & modifiers.alt, "a period typed at another key's place");
    kani::cover!(chord & position.is_none(), "a key sent by a program, with no place");
}

/// What a browser's `key` text is: F10, Alt, or another key.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Named {
    F10,
    Alt,
    Other,
}

/// `key` texts: the two keys and near misses of them (AltGr's own name among them).
const KEYS: [(&str, Named); 12] = [
    ("F10", Named::F10),
    ("Alt", Named::Alt),
    ("AltGraph", Named::Other),
    ("F1", Named::Other),
    ("F11", Named::Other),
    ("f10", Named::Other),
    ("alt", Named::Other),
    ("Alt ", Named::Other),
    ("F100", Named::Other),
    ("", Named::Other),
    ("Control", Named::Other),
    ("Unidentified", Named::Other),
];

/// `code` texts, each with whether it is the place of one of the two Alt keys.
const CODES: [(&str, bool); 10] = [
    ("AltLeft", true),
    ("AltRight", true),
    ("AltGraph", false),
    ("F10", false),
    ("KeyA", false),
    ("ControlLeft", false),
    ("altleft", false),
    ("AltLeft ", false),
    ("", false),
    ("Alt", false),
];

/// Alt or F10 alone is F10 at any place, or Alt at the place of an Alt key, with no Control, Meta or Shift held.
#[kani::proof]
#[kani::unwind(14)]
fn alt_or_f10_alone_is_f10_or_alt_at_an_alt_keys_place_with_nothing_else_held() {
    let (k, c): (usize, usize) = (kani::any(), kani::any());
    kani::assume((k < KEYS.len()) & (c < CODES.len()));
    let ((key, named), (code, alt_place)) = (KEYS[k], CODES[c]);
    let (ctrl, meta, shift): (bool, bool, bool) = (kani::any(), kani::any(), kani::any());
    let alone = is_alt_or_f10_alone(key, code, ctrl, meta, shift);
    assert!(alone == ((named == Named::F10 || (named == Named::Alt && alt_place)) && !(ctrl | meta | shift)));
    kani::cover!(alone & (named == Named::F10) & !alt_place, "F10 at its own place");
    kani::cover!(alone & (code == "AltRight"), "the right Alt");
    kani::cover!(!alone & (key == "AltGraph"), "AltGr");
    kani::cover!(!alone & (named == Named::Alt) & alt_place & shift, "Alt with Shift");
}
