//! Anzeige wie Djangos Filter mit `LANGUAGE_CODE = "de-de"`: `|date:"j. F"`, `|date:"D"`,
//! `|date:"d.m.Y"`.

use chrono::{Datelike, NaiveDate, Weekday};

const MONATE: [&str; 12] = [
    "Januar",
    "Februar",
    "März",
    "April",
    "Mai",
    "Juni",
    "Juli",
    "August",
    "September",
    "Oktober",
    "November",
    "Dezember",
];

/// `|date:"F"`: der Monatsname.
pub fn monat(tag: NaiveDate) -> &'static str {
    let i = usize::try_from(tag.month0()).unwrap_or(0);
    MONATE.get(i).copied().unwrap_or("")
}

/// `|date:"j. F"`: „24. Dezember“.
pub fn tag_monat(tag: NaiveDate) -> String {
    format!("{}. {}", tag.day(), monat(tag))
}

/// `|date:"j. F Y"`: „24. Dezember 2026“.
pub fn tag_monat_jahr(tag: NaiveDate) -> String {
    format!("{}. {} {}", tag.day(), monat(tag), tag.year())
}

/// `|date:"d.m.Y"`: „24.12.2026“.
pub fn datum(tag: NaiveDate) -> String {
    tag.format("%d.%m.%Y").to_string()
}

/// `|date:"D"`: der Wochentag kurz („Mo“ … „So“).
pub fn wochentag_kurz(tag: NaiveDate) -> &'static str {
    match tag.weekday() {
        Weekday::Mon => "Mo",
        Weekday::Tue => "Di",
        Weekday::Wed => "Mi",
        Weekday::Thu => "Do",
        Weekday::Fri => "Fr",
        Weekday::Sat => "Sa",
        Weekday::Sun => "So",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wie_django_de() {
        let t = NaiveDate::from_ymd_opt(2026, 3, 2).unwrap_or_default();
        assert_eq!(tag_monat(t), "2. März");
        assert_eq!(datum(t), "02.03.2026");
        assert_eq!(wochentag_kurz(t), "Mo");
    }
}
