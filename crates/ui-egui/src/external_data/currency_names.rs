//! The names the Currency list of Types and Units shows (owner's ruling (a)): one for each code of but `SYS` and `XXX`
//! ([`diacraft_engine::data_units::offered_currency_codes`]), sorted by name.
//!
//! [`NAMES`] is the table, in its order, each name as it spells it. [`order`] is the order of the list, in one place (owner's ruling
//! (a)).

use std::cmp::Ordering;

use diacraft_engine::data_units::offered_currency_codes;
use diacraft_sort::SharedSort as _;

/// The codes that a newer code of the same name replaced.
const REPLACED: [&str; 4] = ["PLZ", "RUR", "YUN", "CSD"];

/// The name of each currency, by its code.
#[rustfmt::skip]
const NAMES: [(&str, &str); 190] = [
    ("EUR", "Euro"),
    ("USD", "U.S. dollar"),
    ("ATS", "Austrian Schilling"),
    ("AUD", "Australian Dollar"),
    ("BEF", "Belgian Franc"),
    ("CAD", "Canadian Dollar"),
    ("CHF", "Swiss Franc"),
    ("CNY", "Chinese Yuan Renminbi"),
    ("DEM", "German Mark"),
    ("DKK", "Danish Krone"),
    ("ESP", "Spanish Peseta"),
    ("FIM", "Finnish Markka"),
    ("FRF", "French Franc"),
    ("GBP", "British Pound Sterling"),
    ("GRD", "Greek Drachma"),
    ("HKD", "Hong Kong Special Administrative Region (SAR) Dollar"),
    ("HUF", "Hungarian Forint"),
    ("IDR", "Indonesian Rupiah"),
    ("IEP", "Irish Punt"),
    ("ILS", "Israeli Shekel"),
    ("ITL", "Italian Lira"),
    ("JPY", "Japanese Yen"),
    ("KRW", "Korean Won"),
    ("LUF", "Luxembourgian Franc"),
    ("MXN", "Mexican Peso"),
    ("MYR", "Malaysian Ringgit"),
    ("NLG", "Dutch Guilder"),
    ("NOK", "Norwegian Krone"),
    ("NZD", "New Zealand Dollar"),
    ("PHP", "Philippine Peso"),
    ("PLZ", "Polish Zloty"),
    ("PTE", "Portuguese Escudo"),
    ("ROL", "Romanian Leu"),
    ("RUR", "Russian Ruble"),
    ("SEK", "Swedish Kroner"),
    ("SGD", "Singapore Dollar"),
    ("THB", "Thai Baht"),
    ("TWD", "New Taiwan Dollar"),
    ("XEU", "ECU (pre-1998)"),
    ("YUN", "Yugoslavian Dinar"),
    ("ZAR", "South African Rand"),
    ("ARS", "Argentinean Peso"),
    ("BMD", "Bermudian Dollar"),
    ("BOB", "Bolivian Boliviano"),
    ("BRR", "Brazilian Cruziero Real"),
    ("BSD", "Bahamanian Dollar"),
    ("CLP", "Chilean Peso"),
    ("COP", "Colombian Peso"),
    ("CRC", "Costa Rican Colon"),
    ("CZK", "Czech Koruna"),
    ("DOP", "Dominican Peso"),
    ("ECS", "Ecuadorean Sucre"),
    ("EGP", "Egyptian Pound"),
    ("HNL", "Honduran Lempira"),
    ("INR", "Indian Rupee"),
    ("JMD", "Jamaican Dollar"),
    ("JOD", "Jordanian Dinar"),
    ("KWD", "Kuwaiti Dinar"),
    ("MOP", "Macanese Pataca"),
    ("NIO", "Nicaraguan Cordoba Oro"),
    ("PAB", "Panamanian Balboa"),
    ("PEN", "Peruvian Nuevo Sol"),
    ("PKR", "Pakistani Rupee"),
    ("PYG", "Paraguayan Guarani"),
    ("SAR", "Saudi Riyal"),
    ("SIT", "Slovenian Tolar"),
    ("SKK", "Slovakian Koruna"),
    ("SVC", "El Salvadoran Colon"),
    ("TRY", "New Turkish Lira"),
    ("TTD", "Trinidad and Tobago Dollar"),
    ("UYU", "Uruguayan Peso Uruguayo"),
    ("VEB", "Venezuelan Bolivar"),
    ("VND", "Vietnamese Dong"),
    ("BRL", "Brazilian Real"),
    ("PLN", "Polish Zloty"),
    ("RUB", "Russian Ruble"),
    ("YUM", "Yugoslavian Dinar"),
    ("BYB", "Belarusian Ruble"),
    ("UAH", "Ukrainian Hryvnia"),
    ("AFA", "Afghani"),
    ("ALL", "Lek"),
    ("DZD", "Algerian Dinar"),
    ("ADP", "Andorran Peseta"),
    ("AOA", "Kwanza"),
    ("XCD", "East Caribbean Dollar"),
    ("AMD", "Armenian Dram"),
    ("AWG", "Aruban Guilder"),
    ("AZM", "Azerbaijanian Manat"),
    ("BHD", "Bahraini Dinar"),
    ("BDT", "Taka"),
    ("BBD", "Barbados Dollar"),
    ("BYR", "Belarussian Ruble"),
    ("BZD", "Belize Dollar"),
    ("XOF", "CFA Franc BCEAO"),
    ("BTN", "Ngultrum"),
    ("BAM", "Convertible Marks"),
    ("BWP", "Pula"),
    ("BND", "Brunei Dollar"),
    ("BGL", "Lev"),
    ("BGN", "Bulgarian Lev"),
    ("BIF", "Burundi Franc"),
    ("KHR", "Riel"),
    ("XAF", "CFA Franc BEAC"),
    ("CVE", "Cape Verde Escudo"),
    ("KYD", "Cayman Islands Dollar"),
    ("KMF", "Comoro Franc"),
    ("CDF", "Franc Congolais"),
    ("HRK", "Croatian Kuna"),
    ("CUP", "Cuban Peso"),
    ("CYP", "Cyprus Pound"),
    ("DJF", "Djibouti Franc"),
    ("ERN", "Nakfa"),
    ("TPE", "Timor Escudo"),
    ("EEK", "Kroon"),
    ("ETB", "Ethiopian Birr"),
    ("FKP", "Falkland Islands Pound"),
    ("FJD", "Fijian Dollar"),
    ("XPF", "CFP Franc"),
    ("GMD", "Dalasi"),
    ("GEL", "Lari"),
    ("GHC", "Cedi"),
    ("GIP", "Gibraltar Pound"),
    ("GTQ", "Quetzal"),
    ("GNF", "Guinea Franc"),
    ("GWP", "Guinea-Bissau Peso"),
    ("GYD", "Guyana Dollar"),
    ("HTG", "Gourde"),
    ("ISK", "Iceland Krona"),
    ("IRR", "Iranian Rial"),
    ("IQD", "Iraqi Dinar"),
    ("KZT", "Tenge"),
    ("KES", "Kenyan Shilling"),
    ("KPW", "North Korean Won"),
    ("KGS", "Som"),
    ("LAK", "Kip"),
    ("LVL", "Latvian Lats"),
    ("LBP", "Lebanese Pound"),
    ("LSL", "Loti"),
    ("LRD", "Liberian Dollar"),
    ("LYD", "Libyan Dinar"),
    ("LTL", "Lithuanian Litus"),
    ("MKD", "Denar"),
    ("MGF", "Madagascar Franc"),
    ("MWK", "Malawian Kwacha"),
    ("MVR", "Rufiyaa"),
    ("MTL", "Maltese Lira"),
    ("MRO", "Ouguiya"),
    ("MUR", "Mauritius Rupee"),
    ("MDL", "Moldovan Leu"),
    ("MNT", "Tugrik"),
    ("MAD", "Moroccan Dirham"),
    ("MZM", "Metical"),
    ("MMK", "Kyat"),
    ("NAD", "Namibia Dollar"),
    ("NPR", "Nepalese Rupee"),
    ("ANG", "Netherlands Antillian Guilder"),
    ("NGN", "Naira"),
    ("OMR", "Rial Omani"),
    ("PGK", "Kina"),
    ("QAR", "Qatari Rial"),
    ("RWF", "Rwanda Franc"),
    ("SHP", "Saint Helena Pound"),
    ("WST", "Tala"),
    ("STD", "Dobra"),
    ("SCR", "Seychelles Rupee"),
    ("SLL", "Leone"),
    ("SBD", "Solomon Islands Dollar"),
    ("SOS", "Somali Shilling"),
    ("LKR", "Sri Lanka Rupee"),
    ("SDD", "Sudanese Dinar"),
    ("SRG", "Suriname Guilder"),
    ("SZL", "Lilangeni"),
    ("SYP", "Syrian Pound"),
    ("TJR", "Tajik Ruble"),
    ("TJS", "Tajik Somoni"),
    ("TZS", "Tanzanian Shilling"),
    ("TOP", "Pa'anga"),
    ("TND", "Tunisian Dinar"),
    ("TMM", "Manat"),
    ("UGX", "Uganda Shilling"),
    ("AED", "UAE Dirham"),
    ("UZS", "Uzbekistan Sum"),
    ("VUV", "Vatu"),
    ("YER", "Yemeni Rial"),
    ("ZMK", "Zambian Kwacha"),
    ("ZWD", "Zimbabwe Dollar"),
    ("VEF", "Venezuelan Bolivar Fuente"),
    ("MGA", "Malagasy Ariary"),
    ("RSD", "Serbian Dinar"),
    ("CSD", "Serbian Dinar"),
];

/// The name the list gives `code`: its row of the table, else the code itself.
fn name_of(code: &'static str) -> &'static str {
    NAMES.iter().find(|(c, _)| *c == code).map_or(code, |(_, name)| *name)
}

/// The order of two entries of the list, `(code, name)`: by name without regard to letter case, and of two currencies of one name the one in use before the one it replaced.
fn order(a: &(&str, &str), b: &(&str, &str)) -> Ordering {
    let replaced = |code: &str| REPLACED.contains(&code);
    a.1.to_lowercase().cmp(&b.1.to_lowercase()).then_with(|| replaced(a.0).cmp(&replaced(b.0))).then_with(|| a.0.cmp(b.0))
}

/// The entries of the Currency list, `(code, name)`, in [`order`].
pub(super) fn currencies() -> Vec<(&'static str, &'static str)> {
    let mut list: Vec<(&'static str, &'static str)> = offered_currency_codes().into_iter().map(|code| (code, name_of(code))).collect();
    list.shared_sort_by(order);
    list
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn every_offered_currency_has_a_name_of_its_own_row() {
        let offered: BTreeSet<&str> = offered_currency_codes().into_iter().collect();
        let named: BTreeSet<&str> = NAMES.iter().map(|(code, _)| *code).collect();
        assert_eq!(named, offered);
        assert_eq!(NAMES.iter().map(|(_, name)| *name).collect::<BTreeSet<_>>().len(), 186, "four names belong to two codes each");
    }

    #[test]
    fn the_list_is_sorted_by_name_without_regard_to_case() {
        let list = currencies();
        assert_eq!(list.len(), 190);
        assert!(list.windows(2).all(|pair| pair[0].1.to_lowercase() <= pair[1].1.to_lowercase()));
        assert_eq!(list.first(), Some(&("AFA", "Afghani")));
        // Letter case aside: `East Caribbean Dollar` stands before `ECU (pre-1998)`, which capitals first would put the other way.
        let at = |code: &str| list.iter().position(|(c, _)| *c == code).unwrap();
        assert!(at("XCD") < at("XEU"));
    }

    #[test]
    fn of_two_currencies_of_one_name_the_one_in_use_comes_first() {
        let list = currencies();
        let at = |code: &str| list.iter().position(|(c, _)| *c == code).unwrap();
        for (now, replaced) in [("PLN", "PLZ"), ("RUB", "RUR"), ("YUM", "YUN"), ("RSD", "CSD")] {
            assert_eq!(at(now) + 1, at(replaced), "{now} then {replaced}");
        }
    }
}
