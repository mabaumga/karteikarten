//! Echte Umwelt: Uhr des Systems, „heute“ und Tagesgrenzen in der Zeitzone des Dienstes
//! (Django: `TIME_ZONE = "Europe/Berlin"`, mit Sommerzeit), Zufall vom Betriebssystem.

use chrono::{DateTime, Datelike, Days, NaiveDate, Utc};
use jiff::tz::TimeZone;
use karteikarten_domain::ports::{Umwelt, Zeitpunkt};

/// Die Umwelt des Betriebs.
#[derive(Debug, Clone)]
pub struct SystemUmwelt {
    zone: TimeZone,
}

impl Default for SystemUmwelt {
    fn default() -> Self {
        Self {
            zone: TimeZone::get("Europe/Berlin").unwrap_or(TimeZone::UTC),
        }
    }
}

impl SystemUmwelt {
    pub fn neu() -> Self {
        Self::default()
    }

    /// Der Tag der Zeitzone zu einem Zeitpunkt in UTC.
    pub fn tag_von(&self, t: Zeitpunkt) -> NaiveDate {
        let Ok(ts) = jiff::Timestamp::from_second(t.and_utc().timestamp()) else {
            return t.date();
        };
        let d = ts.to_zoned(self.zone.clone()).date();
        NaiveDate::from_ymd_opt(
            i32::from(d.year()),
            u32::from(d.month().unsigned_abs()),
            u32::from(d.day().unsigned_abs()),
        )
        .unwrap_or(t.date())
    }

    /// Beginn eines Tages der Zeitzone in UTC (fällt Mitternacht in eine Lücke der Umstellung,
    /// der erste gültige Zeitpunkt danach; kommt in Europe/Berlin nicht vor).
    fn mitternacht(&self, tag: NaiveDate) -> Zeitpunkt {
        let lokal = tag.and_hms_opt(0, 0, 0).unwrap_or_default();
        let beginn = i16::try_from(tag.year())
            .ok()
            .and_then(|j| {
                jiff::civil::Date::new(
                    j,
                    i8::try_from(tag.month()).ok()?,
                    i8::try_from(tag.day()).ok()?,
                )
                .ok()
            })
            .and_then(|d| d.to_zoned(self.zone.clone()).ok());
        beginn
            .and_then(|z| DateTime::from_timestamp(z.timestamp().as_second(), 0))
            .map_or(lokal, |t| t.naive_utc())
    }
}

impl Umwelt for SystemUmwelt {
    fn jetzt(&self) -> Zeitpunkt {
        Utc::now().naive_utc()
    }

    fn heute(&self) -> NaiveDate {
        self.tag_von(self.jetzt())
    }

    fn tagesgrenzen(&self, tag: NaiveDate) -> (Zeitpunkt, Zeitpunkt) {
        let morgen = tag.checked_add_days(Days::new(1)).unwrap_or(tag);
        (self.mitternacht(tag), self.mitternacht(morgen))
    }

    fn zufallszahl(&self, grenze: usize) -> usize {
        let mut puffer = [0_u8; 8];
        if getrandom::fill(&mut puffer).is_err() {
            return 0;
        }
        let wert = u64::from_le_bytes(puffer);
        let grenze = u64::try_from(grenze.max(1)).unwrap_or(u64::MAX);
        usize::try_from(wert % grenze).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDateTime;

    fn utc(tag: NaiveDate, stunde: u32, minute: u32) -> NaiveDateTime {
        tag.and_hms_opt(stunde, minute, 0).unwrap_or_default()
    }

    fn tag(m: u32, t: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, t).unwrap_or_default()
    }

    #[test]
    fn winter_ist_utc_plus_eins() {
        let u = SystemUmwelt::neu();
        assert_eq!(
            u.tagesgrenzen(tag(12, 24)),
            (utc(tag(12, 23), 23, 0), utc(tag(12, 24), 23, 0))
        );
        assert_eq!(u.tag_von(utc(tag(12, 23), 23, 30)), tag(12, 24));
    }

    #[test]
    fn sommer_ist_utc_plus_zwei() {
        let u = SystemUmwelt::neu();
        assert_eq!(
            u.tagesgrenzen(tag(7, 1)),
            (utc(tag(6, 30), 22, 0), utc(tag(7, 1), 22, 0))
        );
        assert_eq!(u.tag_von(utc(tag(6, 30), 22, 30)), tag(7, 1));
        assert_eq!(u.tag_von(utc(tag(6, 30), 21, 59)), tag(6, 30));
    }

    #[test]
    fn umstellungstage_sind_23_und_25_stunden_lang() {
        let u = SystemUmwelt::neu();
        // 29.03.2026: Sommerzeit beginnt, 25.10.2026: sie endet.
        let (a, b) = u.tagesgrenzen(tag(3, 29));
        assert_eq!((b - a).num_hours(), 23);
        let (a, b) = u.tagesgrenzen(tag(10, 25));
        assert_eq!((b - a).num_hours(), 25);
    }

    #[test]
    fn zufall_bleibt_in_der_grenze() {
        let u = SystemUmwelt::neu();
        assert!((0..100).all(|_| u.zufallszahl(3) < 3));
        assert_eq!(u.zufallszahl(0), 0);
    }
}
