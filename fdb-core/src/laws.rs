//! The law: which law a letter quotes for where you live, how long a broker gets, and where to complain (laws.py).
//! The texts themselves are generated word for word from laws.py into `laws_data.rs`.

pub use crate::laws_data::{NOTICE_DAYS, PLACES, US_PLACES};
use crate::laws_data::{DEADLINE_DAYS, LAW_NAME, LAW_TEXT, REGULATOR};

fn lookup<'a>(table: &'a [(&'a str, &'a str)], key: &str) -> Option<&'a str> {
    table.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
}

pub fn is_place(place: &str) -> bool {
    PLACES.iter().any(|(k, _, _)| *k == place)
}

/// The law a place's letters quote, e.g. `eu` → `gdpr`.
pub fn law_of_place(place: &str) -> Option<&'static str> {
    PLACES.iter().find(|(k, _, _)| *k == place).map(|(_, _, law)| *law)
}

pub fn place_label(place: &str) -> Option<&'static str> {
    PLACES.iter().find(|(k, _, _)| *k == place).map(|(_, label, _)| *label)
}

pub fn deadline_days(law: &str) -> i64 {
    DEADLINE_DAYS.iter().find(|(k, _)| *k == law).map(|(_, d)| *d).unwrap_or(30)
}

pub fn law_name(law: &str) -> &'static str {
    lookup(LAW_NAME, law).unwrap_or_else(|| lookup(LAW_NAME, "policy").unwrap())
}

pub fn law_text(law: &str) -> &'static str {
    lookup(LAW_TEXT, law).unwrap_or_else(|| lookup(LAW_TEXT, "policy").unwrap())
}

/// (who takes complaints, how).
pub fn regulator(law: &str) -> (&'static str, &'static str) {
    REGULATOR
        .iter()
        .find(|(k, _, _)| *k == law)
        .map(|(_, who, how)| (*who, *how))
        .unwrap_or(("", "This tool has no complaint route configured for this location."))
}

/// Regions for browsing the broker list, as commands.BROKER_REGIONS.
pub const BROKER_REGIONS: &[(&str, &[&str])] = &[
    ("Africa", &["south_africa"]),
    ("Asia", &["india", "israel", "japan", "turkey"]),
    ("Europe", &["eu", "uk", "switzerland"]),
    ("North America", &["california", "new_jersey", "us_other", "quebec", "canada_other", "mexico"]),
    ("Oceania", &["australia"]),
    ("South America", &["argentina", "brazil", "chile", "colombia", "ecuador", "peru", "uruguay"]),
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tables() {
        assert_eq!(law_of_place("eu"), Some("gdpr"));
        assert_eq!(law_of_place("california"), Some("ccpa"));
        assert_eq!(deadline_days("gdpr"), 30);
        assert_eq!(deadline_days("ccpa"), 45);
        assert!(law_text("gdpr").starts_with("Under Article 17(1)"));
        assert_eq!(NOTICE_DAYS, 7);
        assert!(PLACES.len() >= 20);
    }
}
