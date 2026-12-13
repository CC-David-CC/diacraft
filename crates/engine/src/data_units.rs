//! The units a data column's values are in: the Measurement units and the Duration units lists of the Types and Units dialog,
//! which `data.columns` takes by their `U` codes (`features/link-data.md`).
//!
//! A number column's unit is one of the lengths and typographic units of the Measurement units of Page Properties ([`crate::lengths`]), or an angle in degrees
//! or radians. The codes of Deg-Min-Sec, Min-Sec and an angle's Seconds are not known yet (census ask), so those three entries are listed, greyed, and the command takes
//! none for them. When a reading gives them, [`UnitCode::Unknown`] becomes a [`UnitCode::Code`] here and nothing else changes.

/// What an entry of a units list gives a column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitCode {
    /// A plain number: no unit.
    Plain,
    /// The `U` code the column is given.
    Code(&'static str),
    /// The reference's code is not known yet: the entry is greyed.
    Unknown,
}

/// One entry of a units list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DataUnit {
    /// The words the list shows.
    pub name: &'static str,
    pub code: UnitCode,
}

const fn coded(name: &'static str, code: &'static str) -> DataUnit {
    DataUnit { name, code: UnitCode::Code(code) }
}

const fn unknown(name: &'static str) -> DataUnit {
    DataUnit { name, code: UnitCode::Unknown }
}

/// The Measurement units list of a number column, in its order (the order is the one census read, 2026-12-13). The first is the default.
pub const NUMBER_UNITS: [DataUnit; 21] = [
    DataUnit { name: "None", code: UnitCode::Plain },
    coded("Inches", "IN_F"),
    coded("Feet and Inches", "F_I"),
    coded("Yards", "YD"),
    coded("Miles", "MI_F"),
    coded("Inches (decimal)", "IN"),
    coded("Feet (decimal)", "FT"),
    coded("Miles (decimal)", "MI"),
    coded("Millimeters", "MM"),
    coded("Centimeters", "CM"),
    coded("Meters", "M"),
    coded("Kilometers", "KM"),
    coded("Picas", "P"),
    coded("Points", "PT"),
    coded("Ciceros", "C"),
    coded("Didots", "D"),
    coded("Degrees", "DEG"),
    unknown("Deg-Min-Sec"),
    unknown("Min-Sec"),
    unknown("Seconds"),
    coded("Radians", "RAD"),
];

/// The Duration units list of a duration column, in its order (the order is the one census read, 2026-12-13).
pub const DURATION_UNITS: [DataUnit; 5] =
    [coded("Days", "ED"), coded("Weeks", "EW"), coded("Hours", "EH"), coded("Minutes", "EM"), coded("Seconds", "ES")];

/// The unit a duration column with none is in: days.
pub const DEFAULT_DURATION_UNIT: &str = "ED";

/// The currencies the window offers a column: every code of but `SYS`, the system's currency, and `XXX`, which shows no symbol (owner's ruling
/// (a)). `data.columns` takes all of them.
pub fn offered_currency_codes() -> Vec<&'static str> {
    diacraft_formula::CURRENCIES.iter().map(|c| c.code).filter(|code| !matches!(*code, "SYS" | "XXX")).collect()
}

/// The code of `list` that `text` names, in any case, as the list spells it. `None` for a code the list does not have.
pub fn unit_code(list: &[DataUnit], text: &str) -> Option<&'static str> {
    list.iter().find_map(|unit| match unit.code {
        UnitCode::Code(code) if code.eq_ignore_ascii_case(text) => Some(code),
        _ => None,
    })
}

/// The codes of `list`, apart at commas, for a refusal that says what is taken.
pub fn unit_codes(list: &[DataUnit]) -> String {
    let codes: Vec<&str> = list
        .iter()
        .filter_map(|unit| match unit.code {
            UnitCode::Code(code) => Some(code),
            UnitCode::Plain | UnitCode::Unknown => None,
        })
        .collect();
    codes.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lengths::MEASURE_UNITS;
    use diacraft_units::{Measure, parse_unit};

    #[test]
    fn the_lists_hold_what_the_dialog_shows() {
        assert_eq!(NUMBER_UNITS.len(), 21);
        let greyed: Vec<&str> = NUMBER_UNITS.iter().filter(|u| u.code == UnitCode::Unknown).map(|u| u.name).collect();
        assert_eq!(greyed, ["Deg-Min-Sec", "Min-Sec", "Seconds"]);
        // The duration order is the one census (2026-12-13) read.
        assert_eq!(DURATION_UNITS.map(|u| u.name), ["Days", "Weeks", "Hours", "Minutes", "Seconds"]);
    }

    /// The order census (2026-12-13) read in the reference's Measurement units list.
    #[test]
    fn the_measurement_units_are_in_the_order_census_c_ldb_7_read() {
        assert_eq!(
            NUMBER_UNITS.map(|unit| unit.name),
            [
                "None",
                "Inches",
                "Feet and Inches",
                "Yards",
                "Miles",
                "Inches (decimal)",
                "Feet (decimal)",
                "Miles (decimal)",
                "Millimeters",
                "Centimeters",
                "Meters",
                "Kilometers",
                "Picas",
                "Points",
                "Ciceros",
                "Didots",
                "Degrees",
                "Deg-Min-Sec",
                "Min-Sec",
                "Seconds",
                "Radians",
            ]
        );
    }

    /// The order census (2026-12-13) read in the reference's Duration units list.
    #[test]
    fn the_duration_units_are_in_the_order_census_c_ldb_7_read() {
        assert_eq!(DURATION_UNITS.map(|unit| unit.name), ["Days", "Weeks", "Hours", "Minutes", "Seconds"]);
    }

    #[test]
    fn every_code_is_a_unit_of_the_formula_language_of_the_right_kind() {
        for unit in NUMBER_UNITS.iter().filter_map(|u| match u.code {
            UnitCode::Code(code) => Some(code),
            _ => None,
        }) {
            let parsed = parse_unit(unit).unwrap_or_else(|| panic!("{unit} is no unit"));
            assert!(matches!(parsed.measure(), Measure::Length | Measure::Angle), "{unit}");
        }
        for unit in DURATION_UNITS {
            let UnitCode::Code(code) = unit.code else { panic!("a duration unit with no code") };
            assert_eq!(parse_unit(code).map(|u| u.measure()), Some(Measure::Duration), "{code}");
        }
        assert!(unit_code(&DURATION_UNITS, DEFAULT_DURATION_UNIT).is_some());
    }

    /// The lengths are spelled as Page Properties spells them, so a column's `Feet and Inches` is the page's.
    #[test]
    fn a_length_has_the_code_page_properties_gives_its_words() {
        for unit in NUMBER_UNITS {
            if let (UnitCode::Code(code), Some(page)) = (unit.code, MEASURE_UNITS.iter().find(|m| m.name == unit.name)) {
                assert_eq!(page.unit.code(), code, "{}", unit.name);
            }
        }
    }

    #[test]
    fn the_window_offers_every_currency_but_the_two_that_name_none() {
        let offered = offered_currency_codes();
        assert_eq!(offered.len(), 190);
        assert!(offered.contains(&"EUR") && !offered.contains(&"SYS") && !offered.contains(&"XXX"));
    }

    #[test]
    fn a_code_is_read_in_any_case_and_no_other_word_is() {
        assert_eq!(unit_code(&NUMBER_UNITS, "cm"), Some("CM"));
        assert_eq!(unit_code(&NUMBER_UNITS, "Centimeters"), None);
        assert_eq!(unit_code(&NUMBER_UNITS, "ED"), None);
        assert_eq!(unit_code(&DURATION_UNITS, "ed"), Some("ED"));
        assert_eq!(unit_code(&NUMBER_UNITS, ""), None);
    }
}
